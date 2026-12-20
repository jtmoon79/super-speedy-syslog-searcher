#!/usr/bin/env python3
"""Generate Cosmopolitan custom Rust target specs from nightly rustc's musl specs.

Deriving from `rustc +nightly -Z unstable-options --target <base> --print target-spec-json`
keeps data-layout, llvm-target, and schema fields aligned with the active nightly.
"""

import json
import os
import subprocess
import sys

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))

COMMON_OVERRIDES = {
    # Cosmopolitan APE loads at a fixed address (-no-pie, -z norelro).
    "position-independent-executables": False,
    "static-position-independent-executables": False,
    "relocation-model": "static",
    "relro-level": "off",
    # Always static, no dynamic loader.
    "crt-static-default": True,
    "crt-static-respected": True,
    "dynamic-linking": False,
    "has-rpath": False,
    "plt-by-default": False,
    # Cosmopolitan supplies ape.o/crt.o and its own linker scripts.
    "crt-objects-fallback": "false",
    "pre-link-objects-fallback": {},
    "post-link-objects-fallback": {},
    # Avoid native ELF TLS (cosmocc builds with -mno-tls-direct-seg-refs);
    # fall back to pthread_key_create which Cosmopolitan implements.
    "has-thread-local": False,
    # Match [profile.ape] and -Z build-std=std,panic_abort.
    "panic-strategy": "abort",
    # Cosmopolitan relies on frame pointers.
    "frame-pointer": "always",
    "linker-flavor": "gnu-cc",
    "executables": True,
}

ARCH_CONFIGS = {
    "x86_64": {
        "base": "x86_64-unknown-linux-musl",
        "linker": "tools/ape/cosmo-ld-x86_64.sh",
        "overrides": {},
    },
    "aarch64": {
        "base": "aarch64-unknown-linux-musl",
        "linker": "tools/ape/cosmo-ld-aarch64.sh",
        # Cosmopolitan targets baseline ARMv8.0 and reserves x18 (thread pointer) and x28.
        "overrides": {"features": "+v8a,+reserve-x18,+reserve-x28"},
    },
}


def load_base_spec(base_target: str, toolchain: str) -> dict:
    cmd = [
        "rustup",
        "run",
        toolchain,
        "rustc",
        "-Z",
        "unstable-options",
        "--target",
        base_target,
        "--print",
        "target-spec-json",
    ]
    out = subprocess.run(cmd, capture_output=True, text=True, check=True)
    return json.loads(out.stdout)


def main() -> int:
    toolchain = os.environ.get("APE_RUST_TOOLCHAIN", "nightly")
    for arch, cfg in ARCH_CONFIGS.items():
        spec = load_base_spec(cfg["base"], toolchain)
        spec.update(COMMON_OVERRIDES)
        spec.update(cfg["overrides"])
        spec["linker"] = cfg["linker"]
        spec["metadata"] = {
            "description": f"Cosmopolitan Libc APE ({arch})",
            "host_tools": False,
            "std": True,
            "tier": 3,
        }
        # Output-only field rejected by rustc when loading a custom JSON spec.
        spec.pop("is-builtin", None)

        out_path = os.path.join(SCRIPT_DIR, f"{arch}-unknown-cosmo.json")
        rendered = json.dumps(spec, indent=2, sort_keys=True) + "\n"
        # Preserve mtime when unchanged so Cargo doesn't invalidate build cache.
        if os.path.exists(out_path):
            with open(out_path, "r", encoding="utf-8") as f:
                if f.read() == rendered:
                    print(f"up-to-date: {out_path}")
                    continue
        with open(out_path, "w", encoding="utf-8") as f:
            f.write(rendered)
        print(f"wrote: {out_path}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
