// The AudioContext resamples to mono 16 kHz. Post 64 ms at a time, never monitor audio.
class VoicePCM extends AudioWorkletProcessor {
  constructor() {
    super();
    this.frame = new Int16Array(1024);
    this.offset = 0;
  }
  process(inputs) {
    const samples = inputs[0]?.[0];
    if (samples) {
      for (const value of samples) {
        this.frame[this.offset++] = Math.max(-32768, Math.min(32767, value * 32768));
        if (this.offset === this.frame.length) {
          this.port.postMessage(this.frame, [this.frame.buffer]);
          this.frame = new Int16Array(1024);
          this.offset = 0;
        }
      }
    }
    return true;
  }
}
registerProcessor("voice-pcm", VoicePCM);
