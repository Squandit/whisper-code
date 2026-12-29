<div align="center">

# whisper-code

voice dictation for coding in rust

</div>

### Setup

You need [Rust](https://rustup.rs), plus a few build tools:

<details>
<summary>Arch Linux</summary>

```sh
sudo pacman -S --needed base-devel cmake clang alsa-lib libpipewire wtype webkit2gtk-4.1 curl wget file openssl appmenu-gtk-module libappindicator-gtk3 librsvg xdotool ollama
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

For turning speech into Rust, start [Ollama](https://ollama.com) and set up the model:

```sh
ollama serve
ollama create speech-to-rust -f Modelfile
```

`ollama serve` keeps running, so use a second terminal for the next line.

### Usage

```sh
cargo run --release
```

Start talking, and your words get typed wherever your cursor is.

The app window is still in progress. To try it, open the project in VS Code, start Live Server, then run:

```sh
cargo install tauri-cli --version "^2.0.0" --locked
cargo tauri dev
```

### Progress/roadmap
[x] Live dictation <br>
[-] Turn into rust code (in progress)<br>
[x] Send text directly to the cursor <br>
[-] App/website (in progress)<br>
[ ] Cursor navigation by voice <br>

Then, start talking! As the project is in early stages, your words only show up in the terminal.

Any feedback is really appreciated!