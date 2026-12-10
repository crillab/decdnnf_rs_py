# decdnnf-py

Python bindings for [decdnnf-rs](https://crates.io/crates/decdnnf_rs/), built using [PyO3](https://github.com/PyO3/pyo3).

## How to build

Compile with [maturin](https://pypi.org/project/maturin/).

You can install `maturin` in a virtual environment:

```
me@machine:~/decdnnf-py$ python3.12 -m venv venv
me@machine:~/decdnnf-py$ source venv/bin/activate
(venv) me@machine:~/decdnnf-py$ pip install maturin[patchelf]
[...]
Successfully installed maturin-1.11.5 patchelf-0.17.2.4
```

> **On Windows**, `patchelf` is not needed; plain `pip install maturin` is sufficient.
> The venv is created with `python -m venv venv` and activated with `venv\Scripts\activate.bat`.

You can then create the Python module and install e.g. in the current virtual environment:

```
(venv) me@machine:~/decdnnf-py$ maturin develop
[...]
🛠 Installed decdnnf-rs-py-0.1.0
```

### Building on Windows

Windows builds are done with the **MinGW (GNU)** toolchain rather than MSVC: the mandatory
`rug` → `gmp-mpfr-sys` dependency compiles the GMP/MPFR/MPC C libraries from source and
deliberately refuses the MSVC target. The MSYS2 **ucrt64** toolchain is required so that the
resulting extension matches the UCRT runtime of the standard python.org CPython builds.

Prerequisites (once):

1. Install [MSYS2](https://www.msys2.org/), then install the ucrt64 toolchain plus the
   GNU build tools. From an MSYS2 prompt:

   ```
   pacman -S --noconfirm mingw-w64-ucrt-x86_64-gcc mingw-w64-ucrt-x86_64-gmp \
     mingw-w64-ucrt-x86_64-mpfr mingw-w64-ucrt-x86_64-mpc mingw-w64-ucrt-x86_64-pkgconf \
     make pkg-config base-devel m4 bison flex texinfo
   ```

2. Install the GNU-hosted Rust toolchain:

   ```
   rustup toolchain install stable-x86_64-pc-windows-gnu
   rustup target add x86_64-pc-windows-gnu
   ```

Build:

```
set "RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu"
set "PATH=C:\msys64\ucrt64\bin;C:\msys64\usr\bin;%PATH%"
rem GMP's libtool cannot handle spaces in its working directory, so keep the
rem Cargo target directory on a space-free path (not inside the checkout).
set "CARGO_TARGET_DIR=C:\msys64\tmp\decdnnf-target"
call venv\Scripts\activate.bat
maturin develop
```

Notes:

- The `gmp-mpfr-sys` dependency is declared with the `c-no-tests` feature (see `Cargo.toml`):
  on Windows/MinGW, MPFR's `tfprintf`/`tsprintf` build-time self-tests fail because the UCRT's
  `vsnprintf` returns `-1` on truncation where glibc returns the required length. The
  libraries themselves are unaffected, and the tests are skipped.
- The `CARGO_TARGET_DIR` line above is only needed when the checkout's own path contains a
  space (e.g. `C:\Users\Someone With A Space\...`), which breaks GNU libtool during the
  GMP/MPFR build.

## How to use

See the `examples` directory.

## License

Decdnnf-py is developed at CRIL (Univ. Artois & CNRS).
It is made available under the terms of the GNU GPLv3 license.
