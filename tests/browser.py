"""Optional offline UI tests. Requires Python Playwright and Edge or Chromium."""
from pathlib import Path
import os
from playwright.sync_api import sync_playwright, expect
from voice_browser import check_voice

root = Path(__file__).resolve().parents[1]
with sync_playwright() as p:
    browser = p.chromium.launch(channel=os.getenv("BROWSER_CHANNEL") or None)
    page = browser.new_page(offline=True, viewport={"width": 1320, "height": 835}, color_scheme="light")
    errors = []
    requests = []
    page.on("pageerror", lambda exc: errors.append(str(exc)[:150]))
    page.on("console", lambda msg: print(msg.text[:200]) if msg.type=="error" else None)
    page.on("request", lambda req: requests.append(req.url[:100]) if req.url.startswith(("http:", "https:")) else None)
    page.goto((root / "docs/preview.html").as_uri())
    expect(page.get_by_role("heading",name="Save an article")).to_be_visible()
    expect(page.get_by_role("button",name="Windows tasks")).to_have_count(0)
    out = os.environ.get("SANDBOX_SCREENSHOTS")
    if out:
        page.screenshot(path=str(Path(out)/"desktop.png"),full_page=True)
    def click(name):
        page.get_by_role("button", name=name, exact=True).click()
    def status(name):
        expect(page.locator(".state")).to_have_text(name,timeout=10000)
    def run():
        click("Run task")
    click("Models")
    click("Load sample into editor")
    expect(page.get_by_label("Action script")).to_have_value('open app "Notes"\nwait ready 500\ntype @note "Bring tea"\nclick @save "Save note"\ndone')
    click("Save an article")
    page.get_by_label("Playback speed").select_option("40")
    run()
    status("Complete")
    expect(page.locator(".surface")).to_contain_text("Saved")
    expect(page.locator(".surface")).to_contain_text("Nishiki")
    click("Browser")
    expect(page.locator(".surface")).to_contain_text("Tips copied")
    page.get_by_label("Describe a task").fill("please email Dana")
    page.get_by_label("Describe a task").press("Enter")
    run()
    status("Needs approval")
    click("Edit")
    page.get_by_label("Revised text").fill("Meet by the river")
    click("Check edit")
    expect(page.locator(".approval")).to_contain_text("Meet by the river")
    click("Approve once")
    status("Complete")
    expect(page.locator(".surface")).to_contain_text("Sent mail")
    click("Run again")
    status("Needs approval")
    click("Deny")
    status("Denied")
    click("Try a protected field")
    run()
    status("Blocked")
    click("Save an article")
    page.get_by_label("Playback speed").select_option("310")
    run()
    page.keyboard.press("Escape")
    status("Paused")
    page.get_by_label("Playback speed").select_option("40")
    click("Resume")
    status("Complete")
    click("Usage & audit")
    expect(page.get_by_role("dialog")).not_to_contain_text("Meet by the river")
    page.get_by_label("Session limit").fill("1")
    click("Apply limits")
    click("Run again")
    status("Limit reached")
    click("Usage & audit")
    page.get_by_label("Session limit").fill("20")
    click("Apply limits")
    click("Resume")
    status("Complete")
    click("Reset task")
    page.set_viewport_size({"width":375,"height":812})
    page.emulate_media(color_scheme="dark",reduced_motion="reduce")
    page.get_by_label("Playback speed").select_option("310")
    page.evaluate("document.fonts.ready")
    if out:
        page.screenshot(path=str(Path(out)/"phone.png"),full_page=True)
    page.get_by_label("Pick a task").select_option("custom")
    run()
    status("Complete")
    expect(page.locator(".surface")).to_contain_text("My first sandbox run")
    for width in (320,360,390,680,700,1024,1160,1440):
        page.set_viewport_size({"width":width,"height":800})
        assert page.locator("body").evaluate("(node)=>node.scrollWidth<=innerWidth"), width
    click("Voice")
    expect(page.get_by_role("button", name="Hold to talk")).to_have_count(0)
    click("Kyoto article")
    page.get_by_label("Voice transcript").fill("Run this")
    click("Check")
    expect(page.get_by_role("button", name="Confirm sandbox task")).to_be_visible()
    if out:
        page.screenshot(path=str(Path(out)/"voice.png"),full_page=True)
    for width in (320,375,680,1024,1160,1440):
        page.set_viewport_size({"width":width,"height":840})
        assert page.locator("body").evaluate("(node)=>node.scrollWidth<=innerWidth"), width
    click("Confirm sandbox task")
    status("Complete")
    expect(page.locator(".surface")).to_contain_text("Nishiki")
    page.get_by_label("Voice transcript").fill("Run this")
    click("Check")
    expect(page.get_by_role("button", name="Confirm sandbox task")).to_have_count(0)
    click("Close voice")
    assert not errors, errors
    assert not requests, requests
    print("Offline browser suite passed. No HTTP requests or JS exceptions.")
    check_voice(browser, root, out)
    browser.close()
