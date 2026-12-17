"""Run the bundled voice UI offline with synthetic frames and instrumented IPC."""
from pathlib import Path
from playwright.sync_api import expect

FIXTURE = """
window.isTauri = true;
window.calls = [];
window.closedTracks = 0;
window.playing = false;
window.deny = true;
window.__TAURI_INTERNALS__ = {
  invoke: async (name, args) => {
    calls.push(name);
    if (name === 'speech_cancel') return;
    if (name === 'speech_stream' && args.pcm.length)
      return {text:'save an article', confidence:100};
    if (name !== 'speech_stream' && name !== 'speech_local') throw Error(name);
    if (window.delay) return new Promise(resolve => {window.resolveTurn = resolve});
    return window.reply;
  }
};
Object.defineProperty(navigator, 'mediaDevices', {value: {
  async getUserMedia() {
    if (deny) throw new DOMException('denied','NotAllowedError');
    const track = {stop(){closedTracks++}};
    return {getTracks:()=>[track],getAudioTracks:()=>[track]};
  }
}});
window.AudioContext = class {
  sampleRate = 16000;
  audioWorklet = {async addModule(){}};
  async resume(){}
  async close(){}
  createMediaStreamSource(){return {connect(){}}}
};
window.AudioWorkletNode = class {
  port = {close(){}};
  constructor() {
    window.framesOf = (count, sample) => {
      for(let i=0;i<count;i++) this.port.onmessage({data:new Int16Array(1024).fill(sample)});
    };
  }
  disconnect(){}
};
const synth = new EventTarget();
synth.getVoices = () => [
  {voiceURI:'offline', localService:true, lang:'en-US', name:'English (United States)'},
  {voiceURI:'remote', localService:false, lang:'en-US', name:'Online only'}
];
synth.speak = utterance => {playing = utterance.voice.localService && utterance.text};
synth.cancel = () => {playing = false};
Object.defineProperty(window, 'speechSynthesis', {value:synth});
window.SpeechSynthesisUtterance = class {constructor(text){this.text=text}};
"""


def check_voice(browser, root, out):
    page = browser.new_page(offline=True, viewport={"width": 1320, "height": 920},
                            user_agent="Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)[:100]))
    page.route("http://tauri.localhost/", lambda route: route.fulfill(
        path=root / "docs/preview.html", content_type="text/html"))
    page.add_init_script(FIXTURE)
    page.goto("http://tauri.localhost/")
    page.set_default_timeout(5000)
    panel = page.get_by_role("region", name="Voice commands")

    def button(name):
        return page.get_by_role("button", name=name, exact=True)

    def free():
        button("Hands-free").click()
        expect(panel).to_contain_text("Listening hands-free")

    button("Voice").click()
    button("Hands-free").click()
    expect(panel).to_contain_text("Microphone access denied")
    page.evaluate("deny=false")
    page.get_by_label("Playback speed").select_option("40")
    page.get_by_label("Idle cutoff").select_option("5")
    speaker = page.get_by_label("Spoken replies")
    expect(speaker.locator("option")).to_have_count(2)
    speaker.select_option("offline")
    button("Kyoto article").click()
    if out:
        page.screenshot(path=str(Path(out) / "windows-voice.png"), full_page=True)
    free()
    page.evaluate("reply={text:'run this',confidence:100}; framesOf(4,3200); framesOf(12,0)")
    expect(panel).to_contain_text("Sandbox task complete.")
    expect(page.locator(".surface")).to_contain_text("Saved")
    assert page.evaluate("playing") == "Sandbox task complete."
    page.evaluate("reply={text:'stop',confidence:50}; framesOf(2,3200)")
    assert not page.evaluate("playing"), "barge-in must interrupt before recognition"
    assert page.evaluate("calls") == ["speech_local"]
    page.evaluate("framesOf(12,0)")
    expect(panel).to_contain_text("Stopped by voice")
    assert page.evaluate("closedTracks") == 1

    button("Reset task").click()
    button("Hold to talk").focus()
    page.keyboard.down("Space")
    expect(panel).to_contain_text("Listening · release to finish")
    page.evaluate("reply={text:'save an article',confidence:60}; framesOf(5,3100)")
    page.keyboard.up("Space")
    expect(button("Confirm sandbox task")).to_be_visible()
    expect(page.locator(".state")).to_have_text("Ready")
    assert page.evaluate("closedTracks") == 2
    button("Discard").click()

    # An in-flight recognition cannot authorize a task after a focus change.
    free()
    page.evaluate("delay=true; framesOf(4,3100); framesOf(12,0)")
    page.wait_for_function("!!window.resolveTurn")
    page.evaluate("""window.dispatchEvent(new Event('blur'));
                     delay=false; resolveTurn({text:'save an article',confidence:100})""")
    expect(panel).to_contain_text("focus changed")
    expect(page.locator(".state")).to_have_text("Ready")
    assert page.evaluate("closedTracks") == 3

    page.get_by_label("Recognition").select_option("stream")
    expect(button("Hands-free")).to_be_disabled()
    panel.get_by_role("checkbox").check()
    page.evaluate("calls=[]")
    free()
    page.evaluate("framesOf(140,0)")
    expect(panel).to_contain_text("Microphone off after silence", timeout=8000)
    page.evaluate("framesOf(10,3100)")
    assert page.evaluate("closedTracks===4 && calls.length===0")
    free()
    page.evaluate("framesOf(5,3100)")
    expect(page.get_by_label("Voice transcript")).to_have_value("save an article")
    expect(page.locator(".state")).to_have_text("Ready")
    page.keyboard.press("Escape")
    expect(panel).to_contain_text("Stopped.")
    assert page.evaluate("calls.at(-1)==='speech_cancel' && closedTracks===5")
    page.get_by_label("Voice transcript").fill("Windows note Bring tea")
    button("Check").click()
    button("Review Windows draft").click()
    expect(page.get_by_role("dialog")).to_contain_text("Voice draft")
    assert page.evaluate("calls.every(name=>name.startsWith('speech_'))")
    assert not errors, errors
    page.close()
    print("Voice UI passed. Permission denial, barge-in, stop, hold, review, blur, idle and cancellation.")
