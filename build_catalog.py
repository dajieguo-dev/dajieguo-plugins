"""用本地 Rust 工具链构建插件中心的独立分发文件。"""
import base64
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parent


def build(manifest, out):
    item = json.loads(manifest.read_text(encoding="utf-8"))
    item["id"] = manifest.parent.name
    subprocess.run([
        "rustc", "--target", "wasm32-unknown-unknown", "--crate-type=cdylib", "--edition=2024",
        "-Copt-level=z", "-Cpanic=abort", "-Cstrip=symbols", "-Clink-arg=-zstack-size=4096",
        str(manifest.with_name("live.rs")), "-o", str(out)
    ], check=True)
    wasm = out.read_bytes()
    item["sha256"] = hashlib.sha256(wasm).hexdigest()
    item["wasm"] = base64.b64encode(wasm).decode("ascii")
    return item


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        plugins = [build(p, Path(tmp) / "live.wasm") for p in sorted(ROOT.glob("plugins/*/live.json"))]
    catalog = {"schema": 1, "plugins": plugins}
    (ROOT / "catalog.json").write_text(json.dumps(catalog, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
