"""Open the generated documentation in a real browser using an offline file URL."""

from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent


def main() -> None:
    """Given the local site, when a reader follows a function link, show its page."""
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(headless=True, args=["--no-sandbox"])
        page = browser.new_page()
        page.set_default_timeout(10_000)
        page.goto((ROOT / "site/index.html").as_uri())
        assert "psychro" in page.title().lower()
        page.locator('a[href$="sat_vap_pres.html"]').first.click()
        assert "sat_vap_pres" in page.locator("h1").inner_text()
        print("browser docs smoke: passed")
        browser.close()


if __name__ == "__main__":
    main()
