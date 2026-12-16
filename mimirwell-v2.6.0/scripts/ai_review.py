import base64
import json
import os
import pathlib
import sys
import requests

OLLAMA_HOST = os.environ.get("OLLAMA_HOST", "http://192.168.0.140:11434").rstrip("/")
OLLAMA_URL = f"{OLLAMA_HOST}/api/chat"
VISION_MODEL = os.environ.get("VISION_MODEL", "qwen3-vl:8b")


def inspect_screenshot(img_path: str, console_log: str) -> dict:
    b64_img = base64.b64encode(pathlib.Path(img_path).read_bytes()).decode()
    prompt = (
        "You are a strict Linux desktop QA engineer. Inspect this UI screenshot and "
        "console log. Return ONLY valid JSON with keys: "
        '{"pass": bool, "visual_defects": [str], "functional_defects": [str], "fix_instructions": str}. '
        "Flag overlapping text, clipped buttons, off-screen drawers, broken alignment, "
        "blank panels, or runtime errors.\n"
        f"Console log:\n{console_log[:3000]}"
    )
    resp = requests.post(
        OLLAMA_URL,
        json={
            "model": VISION_MODEL,
            "stream": False,
            "format": "json",
            "messages": [{"role": "user", "content": prompt, "images": [b64_img]}],
        },
        timeout=120,
    )
    resp.raise_for_status()
    return json.loads(resp.json()["message"]["content"])


if __name__ == "__main__":
    if len(sys.argv) < 3:
        print("Usage: python3 scripts/ai_review.py <screenshot.png> <log_file>")
        sys.exit(2)
    result = inspect_screenshot(sys.argv[1], pathlib.Path(sys.argv[2]).read_text())
    print(json.dumps(result, indent=2))
    sys.exit(0 if result.get("pass") else 1)
