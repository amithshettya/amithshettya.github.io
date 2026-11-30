#!/usr/bin/env python3
"""Render local pages to screenshots and text for design review.

Uses the installed Google Chrome via Playwright, so no browser download is
needed. The mock Google login flow is exercised automatically when --login
is enabled (the default).

Examples:
    python3 scripts/preview.py
    python3 scripts/preview.py --path /tools/leetcode --theme dark
    python3 scripts/preview.py --no-login --path /tools/leetcode
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path
from urllib.parse import quote

from playwright.sync_api import Page, sync_playwright


DEVICES = {
    "desktop": {"width": 1440, "height": 1000},
    "mobile": {"width": 390, "height": 844},
}

THEMES = ("light", "dark")


def slug_for(path: str) -> str:
    value = path.strip("/") or "home"
    return re.sub(r"[^a-z0-9]+", "-", value.lower()).strip("-")


def mock_login(page: Page, base_url: str, next_path: str, email: str | None, name: str | None) -> None:
    next_value = quote(next_path, safe="/")
    page.goto(
        f"{base_url}/auth/google?next={next_value}",
        wait_until="domcontentloaded",
    )
    page.wait_for_selector('form[action="/auth/google/callback"]', timeout=15000)

    if email:
        page.fill("#email", email)
        page.fill("#name", name or email.split("@")[0])
        page.click('button[type="submit"]')
    else:
        page.click('button[data-email="amith@example.com"]')

    page.wait_for_url(f"**{next_path}*", timeout=15000)
    page.wait_for_load_state("networkidle")


def capture(
    page: Page,
    base_url: str,
    path: str,
    theme: str,
    device: str,
    out_dir: Path,
    wait_selector: str | None,
    clicks: list[str],
) -> dict[str, str]:
    page.set_viewport_size(DEVICES[device])
    page.emulate_media(color_scheme=theme)
    page.goto(f"{base_url}{path}", wait_until="networkidle")

    if wait_selector:
        try:
            page.wait_for_selector(wait_selector, timeout=10000)
        except Exception:
            pass

    for selector in clicks:
        page.click(selector)

    # Give the mock-login redirect and the auth fetch a moment to settle.
    page.wait_for_timeout(350)

    name = f"{slug_for(path)}-{theme}-{device}"
    image_path = out_dir / f"{name}.png"
    text_path = out_dir / f"{name}.txt"

    page.screenshot(path=str(image_path), full_page=True)
    text_path.write_text(
        f"URL: {page.url}\nTITLE: {page.title()}\n\n{page.locator('main').inner_text()}",
        encoding="utf-8",
    )

    return {
        "name": name,
        "image": str(image_path),
        "text": str(text_path),
        "url": page.url,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base-url", default="http://127.0.0.1:8787")
    parser.add_argument(
        "--path",
        action="append",
        dest="paths",
        default=None,
        help="Page path to capture. Repeatable. Defaults to both tool pages.",
    )
    parser.add_argument("--out", default=".screenshots")
    parser.add_argument("--theme", choices=("light", "dark", "both"), default="both")
    parser.add_argument("--device", choices=("desktop", "mobile", "both"), default="both")
    parser.add_argument(
        "--wait-selector",
        default=".tool-page",
        help="Optional selector to wait for after navigation.",
    )
    parser.add_argument(
        "--no-login",
        action="store_true",
        help="Skip mock Google login and capture the signed-out state.",
    )
    parser.add_argument("--login-email", default=None)
    parser.add_argument("--login-name", default=None)
    parser.add_argument(
        "--click",
        action="append",
        default=[],
        help="Selector to click after loading. Repeatable.",
    )
    args = parser.parse_args()

    paths = args.paths or ["/tools/leetcode", "/tools/habits"]
    themes = THEMES if args.theme == "both" else (args.theme,)
    devices = tuple(DEVICES) if args.device == "both" else (args.device,)
    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)

    console_errors: list[str] = []
    page_errors: list[str] = []

    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(channel="chrome", headless=True)
        context = browser.new_context()
        page = context.new_page()

        page.on(
            "console",
            lambda message: console_errors.append(message.text)
            if message.type == "error"
            else None,
        )
        page.on("pageerror", lambda error: page_errors.append(str(error)))

        try:
            if not args.no_login:
                mock_login(
                    page,
                    args.base_url,
                    paths[0],
                    args.login_email,
                    args.login_name,
                )

            results = []
            for path in paths:
                for theme in themes:
                    for device in devices:
                        results.append(
                            capture(
                                page,
                                args.base_url,
                                path,
                                theme,
                                device,
                                out_dir,
                                args.wait_selector,
                                args.click,
                            )
                        )

            print(f"Captured {len(results)} view(s) in {out_dir}/")
            for result in results:
                print(f"  {result['name']}: {result['image']}")
        finally:
            browser.close()

    if console_errors:
        print("\nConsole errors:", file=sys.stderr)
        for error in console_errors:
            print(f"  {error}", file=sys.stderr)

    if page_errors:
        print("\nPage errors:", file=sys.stderr)
        for error in page_errors:
            print(f"  {error}", file=sys.stderr)

    return 1 if page_errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
