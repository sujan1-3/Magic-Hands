"""Local Vosk WebSocket provider. No audio files, model downloads or cloud calls."""
import argparse
import asyncio
import json
from pathlib import Path

from vosk import KaldiRecognizer, Model, SetLogLevel
from websockets.asyncio.server import serve
from websockets.exceptions import ConnectionClosed


async def transcribe(socket, model):
    try:
        # The native client has no Origin. Decline cross-site browser connections.
        async with asyncio.timeout(25):
            config = json.loads(await socket.recv())["config"]
            if config.get("sample_rate") != 16000:
                return
            recognizer = KaldiRecognizer(model, 16000)
            recognizer.SetWords(True)
            remaining = 15 * 16000 * 2
            async for data in socket:
                if data == '{"eof" : 1}':
                    await socket.send(await asyncio.to_thread(recognizer.FinalResult))
                    return
                if not isinstance(data, bytes) or not data or len(data) % 2:
                    return
                remaining -= len(data)
                if remaining < 0:
                    return
                final = await asyncio.to_thread(recognizer.AcceptWaveform, data)
                await socket.send(recognizer.Result() if final else recognizer.PartialResult())
    except (ConnectionClosed, TimeoutError, KeyError, ValueError, TypeError):
        return


async def main(model_dir):
    SetLogLevel(-1)
    model = Model(str(model_dir))
    async with serve(lambda ws: transcribe(ws, model), "127.0.0.1", 2700,
                     origins=[None], max_size=32768, compression=None):
        print("Vosk ready on 127.0.0.1:2700. Press Ctrl+C to stop.", flush=True)
        await asyncio.Future()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("model", type=Path, help="Extracted Vosk model directory")
    try:
        asyncio.run(main(parser.parse_args().model))
    except KeyboardInterrupt:
        pass
