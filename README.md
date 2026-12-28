<div align="center">

# whisper-code

voice dictation for coding in rust

</div>

### Setup

You need [Rust](https://rustup.rs), plus a few build tools:

<details>
<summary>Arch Linux</summary>

```sh
sudo pacman -S --needed base-devel cmake clang alsa-lib wtype
```

</details>

<details>
<summary>macOS (untested)</summary>

```sh
brew install cmake
```

</details>

<details>
<summary>Windows (untested)</summary>

```powershell
winget install Kitware.CMake LLVM.LLVM
winget install Microsoft.VisualStudio.2022.BuildTools --override "--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

</details>

Then download the project and the speech model (on Windows, use `curl.exe` instead of `curl`):

```sh
git clone https://github.com/Squandit/whisper-code
cd whisper-code
mkdir models
curl -L -o models/ggml-base.en.bin https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.en.bin
```

### Usage

```sh
cargo run --release
```

### Progress/roadmap
[x] Live dictation <br>
[ ] Turn into rust code <br>
[x] Send text directly to the cursor <br>
[ ] UI/website <br>
[ ] Cursor navigation by voice <br>

Then, start talking! As the project is in early stages, your words only show up in the terminal.

Any feedback is really appreciated!