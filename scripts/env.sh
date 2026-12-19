# Windows (Git Bash) build environment. Usage: source scripts/env.sh
# freetype-sys 0.23 doesn't find zlib.h with MSVC, so point the C compiler at the copy in libz-sys.
cargo fetch --locked --quiet
zlib=$(ls -d "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/libz-sys-*/src/zlib | tail -1)
export CFLAGS_x86_64_pc_windows_msvc="-I$(cygpath -m "$zlib")"
unset zlib
