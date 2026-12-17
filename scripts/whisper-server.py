"""Opt-in CPU dictation for Windows. No runtime hub access or audio files."""
import argparse
import asyncio
import hashlib
import json
import os
from pathlib import Path
import urllib.request

REVISION = "3d3d5dee26484f91867d81cb899cfcf72b96be6c"
BASE = f"https://huggingface.co/Systran/faster-whisper-base.en/resolve/{REVISION}"
HASHES = {
    "config.json": "f3bc3821e9fc76a27bae538e11ae5b677dcdd352b4600429ce7951d398569aeb",
    "model.bin": "2a166925539a16005f14ff328359f9b9adb9dc4fb631bb3b227526862e93e2ef",
    "tokenizer.json": "929c5252409436dce1b38a75d1abbcb5e132d170d8e324e4e04ed915fa2d22df",
    "vocabulary.txt": "ff77588746d3a2595d32ab5b69ffd7b95ce2441ac57533cb66fc3eb575a115cf",
}


def verify(folder, download):
    if download:
        folder.mkdir(exist_ok=True, parents=True)
    for name, expected in HASHES.items():
        path = folder / name
        if download and not path.exists():
            with urllib.request.urlopen(f"{BASE}/{name}", timeout=120) as response:
                data = response.read(155_000_000)
            if hashlib.sha256(data).hexdigest() != expected:
                raise ValueError(f"Unexpected download hash for {name}")
            with path.open("xb") as out:
                out.write(data)
        with path.open("rb") as src:
            digest = hashlib.file_digest(src, "sha256").hexdigest()
        if digest != expected or path.is_symlink():
            raise ValueError(f"Checksum mismatch for {name}")
    if {p.name for p in folder.iterdir()} != HASHES.keys():
        raise ValueError("Use a dedicated model folder with only the four pinned files.")


def decode(model, pcm):
    import numpy as np
    audio = np.frombuffer(pcm, dtype="<i2").astype(np.float32) / 32768
    segments, _ = model.transcribe(audio, language="en", beam_size=3, temperature=0,
                                   condition_on_previous_text=False)
    return " ".join(s.text.strip() for s in segments).strip()


async def main(folder):
    os.environ["HF_HUB_OFFLINE"] = "1"
    from faster_whisper import WhisperModel
    from websockets.asyncio.server import serve
    from websockets.exceptions import ConnectionClosed
    model = WhisperModel(str(folder.resolve()), device="cpu", compute_type="int8",
                         local_files_only=True, cpu_threads=4)
    guard = asyncio.Lock()

    async def handle(ws):
        pcm = bytearray()
        try:
            async with asyncio.timeout(35):
                settings = json.loads(await ws.recv())["config"]
                if settings.get("sample_rate") != 16000 or guard.locked():
                    return
                async with guard:
                    async for msg in ws:
                        if msg == '{"eof" : 1}' and pcm:
                            text = await asyncio.to_thread(decode, model, bytes(pcm))
                            await ws.send(json.dumps({"text": text}))
                            return
                        if not isinstance(msg, bytes) or len(msg) % 2 or len(pcm) + len(msg) > 480000:
                            return
                        pcm.extend(msg)
                        await ws.send('{"partial":""}')
        except (ConnectionClosed, TimeoutError, ValueError, KeyError, TypeError):
            return
        finally:
            pcm.clear()

    async with serve(handle, "127.0.0.1", 2701, origins=[None],
                     compression=None, max_size=32768):
        print("Verified Whisper base.en ready on 127.0.0.1:2701", flush=True)
        await asyncio.Future()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--download", action="store_true", help="Fetch missing pinned files")
    args = parser.parse_args()
    verify(args.folder, args.download)
    try:
        asyncio.run(main(args.folder))
    except KeyboardInterrupt:
        pass
