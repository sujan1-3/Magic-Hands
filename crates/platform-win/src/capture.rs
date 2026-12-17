//! Window-only, in-memory verification. Never expose frame pixels or OCR to the renderer.
use crate::{Result, View, eyes::Eyes, overlay, tiles};
use windows::{
    Graphics::{
        Capture::*,
        DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat},
        Imaging::SoftwareBitmap,
    },
    Media::Ocr::OcrEngine,
    Storage::Streams::{Buffer, DataReader},
    Win32::{
        Foundation::{HMODULE, HWND},
        Graphics::{Direct3D::D3D_DRIVER_TYPE_HARDWARE, Direct3D11::*, Dxgi::IDXGIDevice},
        System::WinRT::{
            Direct3D11::CreateDirect3D11DeviceFromDXGIDevice,
            Graphics::Capture::IGraphicsCaptureItemInterop,
        },
    },
    core::Interface,
};
const UNAVAILABLE: &str =
    "Window capture unavailable. Check permissions or turn off visual checks.";
pub struct Visual {
    view: View,
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    size: windows::Graphics::SizeInt32,
    last: Vec<u64>,
}
impl Drop for Visual {
    fn drop(&mut self) {
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}
impl Visual {
    pub fn start(eyes: &Eyes, v: View) -> Result<Self> {
        eyes.capture_allowed(v)?;
        let mut visual = Self::open(v).map_err(|_| UNAVAILABLE)?;
        visual.frame(eyes, None, None)?;
        Ok(visual)
    }
    fn open(v: View) -> windows::core::Result<Self> {
        let interop = windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
        // SAFETY: only the validated task window, never a monitor or the entire desktop.
        let item: GraphicsCaptureItem = unsafe { interop.CreateForWindow(HWND(v.handle as _))? };
        let size = item.Size()?;
        if !(1..=4096).contains(&size.Width)
            || !(1..=4096).contains(&size.Height)
            || size.Width as i64 * size.Height as i64 > 9_000_000
        {
            return Err(windows::core::Error::from_hresult(
                windows::Win32::Foundation::E_INVALIDARG,
            ));
        }
        let mut d = None;
        let device: IDirect3DDevice = unsafe {
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut d),
                None,
                None,
            )?;
            let dxgi: IDXGIDevice = d.ok_or_else(windows::core::Error::empty)?.cast()?;
            CreateDirect3D11DeviceFromDXGIDevice(&dxgi)?.cast()?
        };
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
            &device,
            DirectXPixelFormat::B8G8R8A8UIntNormalized,
            2,
            size,
        )?;
        let session = pool.CreateCaptureSession(&item)?;
        session.StartCapture()?;
        Ok(Self {
            view: v,
            pool,
            session,
            size,
            last: Vec::new(),
        })
    }
    pub(crate) fn thumbnail(eyes: &Eyes, v: View) -> Result<Vec<u8>> {
        eyes.capture_allowed(v)?;
        let mut capture = Self::open(v).map_err(|_| UNAVAILABLE)?;
        let mut png = Vec::new();
        capture.frame(eyes, None, Some(&mut png))?;
        eyes.capture_allowed(v)?;
        Ok(png)
    }
    fn frame(
        &mut self,
        eyes: &Eyes,
        expected: Option<&str>,
        output: Option<&mut Vec<u8>>,
    ) -> Result<(usize, Option<bool>)> {
        eyes.capture_allowed(self.view)?;
        for _ in 0..50 {
            overlay::delay(20)?;
            let Ok(frame) = self.pool.TryGetNextFrame() else {
                continue;
            };
            let size = frame.ContentSize().map_err(|_| UNAVAILABLE)?;
            if size != self.size {
                return Err("The capture size changed. Check the window.");
            }
            let image = SoftwareBitmap::CreateCopyFromSurfaceAsync(
                &frame.Surface().map_err(|_| UNAVAILABLE)?,
            )
            .and_then(|op| op.join())
            .map_err(|_| UNAVAILABLE)?;
            let _ = frame.Close();
            let len = (size.Width * size.Height * 4) as usize;
            let buf = Buffer::Create(len as u32).map_err(|_| UNAVAILABLE)?;
            image.CopyToBuffer(&buf).map_err(|_| UNAVAILABLE)?;
            let mut bytes = vec![0; len];
            DataReader::FromBuffer(&buf)
                .and_then(|r| r.ReadBytes(&mut bytes))
                .map_err(|_| UNAVAILABLE)?;
            if let Some(out) = output {
                let (w, h) = (size.Width as usize, size.Height as usize);
                let stride = w.max(h).div_ceil(640).max(2);
                let mut rgb = Vec::new();
                for y in (0..h).step_by(stride) {
                    for x in (0..w).step_by(stride) {
                        let i = (y * w + x) * 4;
                        rgb.extend_from_slice(&[bytes[i + 2], bytes[i + 1], bytes[i]]);
                    }
                }
                bytes.fill(0);
                let mut enc =
                    png::Encoder::new(out, w.div_ceil(stride) as u32, h.div_ceil(stride) as u32);
                enc.set_color(png::ColorType::Rgb);
                enc.set_depth(png::BitDepth::Eight);
                let mut writer = enc.write_header().map_err(|_| UNAVAILABLE)?;
                writer.write_image_data(&rgb).map_err(|_| UNAVAILABLE)?;
                writer.finish().map_err(|_| UNAVAILABLE)?;
                rgb.fill(0);
                let _ = image.Close();
                return Ok((0, None));
            }
            let hashes = tiles(&bytes, size.Width as usize, size.Height as usize);
            bytes.fill(0);
            let changes = self
                .last
                .iter()
                .zip(&hashes)
                .filter(|(a, b)| a != b)
                .count();
            self.last = hashes;
            eyes.check(self.view)?;
            let found = expected.and_then(|text| {
                OcrEngine::TryCreateFromUserProfileLanguages()
                    .and_then(|o| o.RecognizeAsync(&image))
                    .and_then(|r| r.join())
                    .and_then(|r| r.Text())
                    .ok()
                    .map(|t| t.to_string().to_lowercase().contains(&text.to_lowercase()))
            });
            let _ = image.Close();
            return Ok((changes, found));
        }
        Err(UNAVAILABLE)
    }
    pub fn finish(mut self, eyes: &Eyes, expected: &str) -> Result<String> {
        // Drain old frames before the verification keyframe.
        for _ in 0..2 {
            if let Ok(f) = self.pool.TryGetNextFrame() {
                let _ = f.Close();
            }
        }
        let (changes, ocr) = self.frame(eyes, Some(expected), None)?;
        Ok(format!(
            " · {changes} changed tiles · {}",
            match ocr {
                Some(true) => "OCR matched",
                Some(false) => "OCR inconclusive",
                None => "OCR unavailable",
            }
        ))
    }
}
