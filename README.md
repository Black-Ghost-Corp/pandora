# Pandora

[![Release](https://img.shields.io/github/v/release/Black-Ghost-Corp/pandora?sort=semver)](https://github.com/Black-Ghost-Corp/pandora/releases/latest)
[![License](https://img.shields.io/badge/license-Apache%202.0-blue.svg)](LICENSE)
![Platform](https://img.shields.io/badge/Windows-10%20%7C%2011%20(64--bit)-0078D4)

**English** | [Português](README.pt-BR.md)

![Pandora: AI on a USB stick, no internet. On the left, the chat running Qwen3.5 4B; on the right, the program on the USB stick and the measurement of 0 external connections.](.github/assets/pandora-hero.png)

Pandora turns a USB stick into a private AI chat for Windows. Plug it in, open one file and talk to an AI that runs **on your own computer**, with nothing to install and no internet connection.

It checks what the computer has, suggests a model (the file that contains the AI) and opens the chat in your browser. The suggestion is only a hint: you can load any model in GGUF format, even one that does not fit well.

### [⬇ Download Pandora for Windows](https://github.com/Black-Ghost-Corp/pandora/releases/latest/download/Pandora-windows-x64.zip) (23 MB)

Then follow the [step-by-step guide](#step-by-step). No programming knowledge needed.

> [!IMPORTANT]
> Chats are saved on the USB stick **without a password or encryption**. Anyone who has the stick can read them. See [Your chats](#your-chats).

## Contents

- [Why Pandora](#why-pandora)
- [What you need](#what-you-need)
- [Step by step](#step-by-step)
- [What is on the screen](#what-is-on-the-screen)
- [Models](#models)
- [Your chats](#your-chats)
- [Updating](#updating)
- [Privacy](#privacy)
- [Troubleshooting](#troubleshooting)
- [Known limits](#known-limits)
- [Building from source](#building-from-source)
- [Development](#development)
- [Contributing](#contributing)
- [License](#license)

## Why Pandora

- **Private.** Pandora and its engine do not access the internet. What you type stays on the computer and the USB stick.
- **Portable.** Everything lives in one folder. Take it from one computer to another, with your models and chats.
- **Nothing to install.** No account, no setup, no administrator password.
- **It suggests, you decide.** It reads the memory and graphics card and suggests a model that should run well. No choice is ever blocked.
- **English and Portuguese.** The screens open in Portuguese if your Windows is in Portuguese, and in English otherwise. A button switches them at any time.
- **Open source.** Apache 2.0, with the engine from [llama.cpp](https://github.com/ggml-org/llama.cpp).

## What you need

| | |
|---|---|
| Computer | Windows 10 or 11, 64-bit |
| Free memory (RAM) | about 2.5 GB for the smaller model (2B) or 4 GB for the larger one (4B) |
| Graphics card | optional; a dedicated one makes answers much faster |
| Browser | an up-to-date Edge, Chrome, Brave or Firefox (mid-2024 or newer) |
| USB stick | 8 GB or more. Pandora with both models takes 4.1 GB |

A USB 3 stick opens models much faster than a USB 2.0 one. No stick? A folder on the computer works too.

## Step by step

You do steps 1 to 3 only once, with internet. After that, everything works offline.

### 1. Download Pandora

Click **[Pandora-windows-x64.zip](https://github.com/Black-Ghost-Corp/pandora/releases/latest/download/Pandora-windows-x64.zip)** and wait for the download to finish. If the browser warns that the file is not commonly downloaded, choose **Keep**. In Edge, point to the download, click **⋯**, then **Keep**, and confirm.

<details>
<summary>Optional: check that the file is intact</summary>

In PowerShell, run the command below and compare the result with the [SHA256SUMS](https://github.com/Black-Ghost-Corp/pandora/releases/latest/download/SHA256SUMS) file of the release, which opens in Notepad. Uppercase and lowercase do not matter:

```powershell
Get-FileHash "$HOME\Downloads\Pandora-windows-x64.zip"
```

</details>

### 2. Extract it to the USB stick

1. Plug in the USB stick and note its letter in File Explorer. This guide uses `E:`; if yours is different, use yours.
2. Open your **Downloads** folder, right-click `Pandora-windows-x64.zip` and choose **Extract All**.
3. In the destination field, delete what is there, type `E:\` and click **Extract**.

The stick now has a `Pandora` folder. Your other files are not touched and nothing is formatted.

### 3. Download a model

The model is the AI itself, and it is a separate file. Choose one:

| Your computer | Model | Size |
|---|---|---|
| Dedicated graphics card with 6 GB or more | [Qwen3.5 4B](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/main/Qwen3.5-4B-Q4_K_M.gguf?download=true) | 2.7 GB |
| Any other | [Qwen3.5 2B](https://huggingface.co/unsloth/Qwen3.5-2B-GGUF/resolve/main/Qwen3.5-2B-Q4_K_M.gguf?download=true) | 1.3 GB |

To check your graphics card, press **Ctrl+Shift+Esc**, open **Performance**, click **GPU** and look at **Dedicated GPU memory**. Still not sure, or using the stick on several computers? Download both, and Pandora suggests one on each computer.

When the download finishes, copy the `.gguf` file from **Downloads** into the `modelos` (models) folder, inside `Pandora`. The stick should look like this:

```text
E:\Pandora
├── Pandora.exe      open this one
├── modelos          the models go here (.gguf files)
├── runtime          the engine that runs the models
├── licencas         third-party licenses
├── LEIA-ME.txt      quick help in Portuguese
└── READ-ME.txt      quick help in English
```

### 4. Open Pandora

Open the `Pandora` folder on the USB stick and double-click **`Pandora.exe`** (Windows may show it as just **Pandora**).

> [!NOTE]
> The first time, Windows may show a box titled **Windows protected your PC**, because Pandora has no digital signature yet. If you downloaded it from this page, click **More info** and then **Run anyway**.

The chat opens in a browser window and the model starts loading. While it loads, its progress appears next to the model's name, at the top. When that disappears, the model is ready:

![Pandora's first screen: the model's name at the top, the message box in the middle and the chat list on the left.](.github/assets/first-screen.png)

Are the screens in Portuguese? Click **English**, the button with the globe, at the bottom left. If the sidebar is hidden, open it with the icon in the top left corner. The choice is saved on the USB stick.

Loading depends on the USB stick. On a USB 2.0 stick, the 4B model took 75 seconds the first time and 4 seconds when reopened right after.

### 5. Chat

Type your message and press **Enter**. **Shift+Enter** starts a new line. You can type while the model is still loading, but it only sends once the model is ready.

AI models make mistakes, and small ones make more. Check anything important.

### 6. Quit and remove the stick

Click **Quit**, at the bottom left. When the screen says **Pandora has quit**, close the window and remove the USB stick. If the sidebar is hidden, open it with the icon in the top left corner.

**Closed the window by accident?** Open `Pandora.exe` again. The program waits about 20 seconds before quitting by itself, and within that time the chat comes back right away.

Next time, on any computer, you only need steps 4 to 6.

## What is on the screen

| On the screen | What it does |
|---|---|
| Model name, at the top | switches models |
| **Summarize a text**, **Write an email**, **Explain a topic**, **Help with code** | start a message for you |
| **New chat** | starts another chat |
| **Search by title** | filters the saved chats |
| **⋯** next to a chat | **Rename** or **Delete**; to delete, click again on **Delete for good?** |
| **Think** | the model thinks before answering; helps with hard questions and takes longer |
| Send button, during an answer | stops it; the **Esc** key does the same |
| Icons under the answer | copy the text or generate another answer |
| Pencil under your last question | edits it and sends it again |
| **Models and computer** | shows what the PC has, the models and the settings |
| **Português** | switches the screens to Portuguese; to switch back, click **English**, in the same place |
| **Quit** | closes Pandora and the engine |

The language button changes only the screens. The AI answers in the language you write in.

Some icons only appear when you point at the chat or the question.

When you generate another answer, use the arrows under it to see the earlier ones. They disappear when you send the next message or close the window; the one on screen is the one that is saved. Editing a question replaces both the question and its answer.

## Models

### Switching

Click the model's name, at the top, and choose another one. Pandora remembers the choice for each computer: it can be a large model on one PC and a small one on another.

### Adding

1. Download a `.gguf` file. [Hugging Face](https://huggingface.co/models?library=gguf) has thousands: on the model's page, open **Files and versions** and click the download arrow next to the file. In **Models and computer**, Pandora can also point to one that suits your PC.
2. Copy the file into the `modelos` folder. The **Open models folder** button, in **Models and computer**, takes you there.
3. Click the model's name, at the top. The new one is in the list.

To use a model that is on the computer without copying it, right-click the file and choose **Copy as path** (on Windows 10, hold **Shift** while you right-click). Paste it in the box at the bottom of **Models and computer** and click the **Load** button next to it.

- **Which version to download:** when in doubt, the one with `Q4_K_M` in its name. It is a good balance between size and quality.
- **What size to choose:** the number with a B in the name (2B, 4B, 9B) is the size of the model. Larger ones tend to answer better and need more memory. The file must fit, with room to spare, in the graphics card's memory, in the free RAM or in both added together. If it does not fit, the model is read from the disk while it answers: it works, but very slowly.
- **Models split into parts** (`-00001-of-00003`): copy all the parts into the same folder.
- **Files of 4 GB or more** do not fit on a USB stick formatted as FAT32. If yours is FAT32, format it as exFAT first; this erases everything on it.

### How the suggestion works

Pandora reads the free memory, the graphics cards and the header of each model, and estimates the speed. It suggests the largest model that still answers at a comfortable reading pace, about 15 tokens (pieces of words) per second. Nothing is blocked: if loading fails, it tries again using only the processor before showing an error.

The graphics chip built into the processor is not used automatically. On the Intel UHD we tested, it was almost 4 times slower than the processor itself.

### Model settings

They are in **Models and computer**. Click **Model settings** to open them. They apply to the next model you load.

| Setting | What it is for |
|---|---|
| **Context (tokens)** | how much of the chat the model can see. Empty means automatic: 16,384 or 8,192. A larger value uses more memory |
| **Processing** | **Automatic**; **Graphics card, including integrated graphics**; or **Processor only** |
| **Extra llama-server options** | for those who know llama.cpp, for example `--temp 0.7` |

## Your chats

They are saved automatically at the end of each answer, in the `dados\conversas` (data\chats) folder next to `Pandora.exe`. Each one is a JSON file that any text editor opens. The model's thinking is not saved, only the answer.

- **Backup:** copy the `dados` folder.
- **Delete all chats:** close Pandora and delete the `dados\conversas` folder.
- **Remove Pandora:** close it and delete the whole `Pandora` folder. This also deletes your chats and models.
- **Move to another stick:** copy the whole `Pandora` folder. Leave out `dados` if you do not want your chats to go along.

> [!IMPORTANT]
> Chats have no password or encryption. If that matters to you, protect the whole USB stick, for example with BitLocker To Go. Turning it on requires Windows Pro; Home does not offer it.

## Updating

1. Close Pandora with **Quit**.
2. Download `Pandora-windows-x64.zip` from the [new version](https://github.com/Black-Ghost-Corp/pandora/releases/latest) and extract it to the same place, as in step 2.
3. When Windows asks, choose **Replace the files in the destination**.

Your models and chats stay where they are.

## Privacy

**What Pandora does:**

- Pandora and its engine do not access the internet. The program is built without HTTPS support and connects only to the computer itself (`127.0.0.1`); the engine runs with `--offline`.
- The chat can only be reached from this computer, and it requires a random key that changes every time Pandora opens. Other sites open in the browser cannot use it.
- The page loads nothing from outside. Links written by the model appear as plain text and cannot be clicked.
- The browser's spell checker, writing suggestions and translator are turned off on the page, because some of them send its text to the internet. The page is also built so that Edge and Chrome autofill do not look it up online.
- In Edge, Chrome, Brave and Firefox, the chat opens in a private window, with no history. Without any of them, it opens in the default browser, in a regular window.

**What it does not control:**

- **The browser is a separate program** and may connect to its maker on its own, for example to update itself. For no traffic at all, turn the network off: Pandora works the same.
- The **See the download page** link opens Hugging Face when you click it.
- An infected computer can see the screen, the keyboard and the memory.
- Windows may keep traces that the program was opened and write part of the memory to disk.

## Troubleshooting

| What you see | What to do |
|---|---|
| Windows does not offer **Run anyway** | Smart App Control is on, and Pandora will not open on that PC. Use another one. |
| **Engine not found** | You probably opened Pandora from inside the ZIP. Extract it first, as in [step 2](#2-extract-it-to-the-usb-stick). If you copied it by hand, copy the `runtime` folder too. |
| **Add a model to get started** | Copy a `.gguf` file into the `modelos` folder, as in [step 3](#3-download-a-model). Then click **Choose a model**, at the top, and pick it. |
| **Normal loading failed, so I am using compatibility mode** | Usually, memory ran short on the graphics card or on the computer. It works, but slowly. Close games and heavy programs, check that drive C: is not full, and click **Reload** next to the model, in **Models and computer**. If it keeps happening, reduce the context there and reload. |
| **This model did not open, not even in compatibility mode** | Reduce the context in **Models and computer** or choose a smaller model. If you downloaded the file, it may be incomplete: download it again. |
| **The model stopped working** | Click its name, at the top, to load it again. |
| **The chat is longer than this model can hold** | Shorten the text, start a new chat or increase the context. |
| Answers are slow | Use a smaller model. Close games and heavy programs, and plug the laptop in. |
| **This chat was not saved** | Check whether the stick is full, loose or write-protected. |
| **This tab is not connected to the USB stick** | Close the tab and open `Pandora.exe`. The address does not work on its own. |
| **Pandora was closed** | Open `Pandora.exe` again. |
| Windows says the stick is in use | Click **Quit** and close the stick's folder in File Explorer. |
| The window never finishes opening, or all of them stop responding | Too many Pandora windows are open; the browser handles about five. Close the extra ones. |

## Known limits

- The screens are in English and Portuguese only. The folder names (`modelos`, `dados`) are in Portuguese in both.
- Speeds are estimates, calibrated on a single computer (RTX 3050 Laptop with 6 GB, i7-13650HX).
- It has not been tested with AMD or Intel Arc cards, on PCs without a graphics card, or on Windows 10.
- With a game or another graphics-heavy program open, Windows reports more free video memory than there really is. Loading on the card may fail, and Pandora then uses only the processor.
- It does not accept images or files yet: text only.

## Building from source

Most people do not need this: the [ready-made version](#step-by-step) is the same program.

1. Install [Visual Studio 2022 or later](https://visualstudio.microsoft.com/downloads/) first. The Community edition or the Build Tools will do. Select **Desktop development with C++**. If you already have 2022, update it: it must be version 17.10 or later.
2. Then install [Rust](https://rustup.rs). Open the installer and press **Enter** to accept the default.
3. Download this project (**Code**, then **Download ZIP**) and extract it to a folder with a short path, such as `C:\project`.
4. Open the folder that contains `scripts`, right-click an empty area and choose **Open in Terminal**. On Windows 10, hold **Shift** while clicking and choose **Open PowerShell window here**. Then run:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\montar.ps1 -Destino E:\Pandora -BaixarModelo
```

The script builds Pandora, downloads the engine and both models (4 GB in total), checks each download and copies everything. There is no progress bar; wait for **Done**. It does not format the stick or touch your other files.

| To | Change the end of the command to |
|---|---|
| Update Pandora and the engine only | `-Destino E:\Pandora` |
| Bring a model you already have | `-Destino E:\Pandora -Modelo "C:\path\model.gguf"` |
| Build into a folder on the computer | `-Destino C:\Pandora -BaixarModelo` |

| What you see | What to do |
|---|---|
| The argument **scripts\montar.ps1** does not exist | The terminal is in another folder. Open it where the `scripts` folder is. |
| **Rust not found** | Install Rust and open a new terminal. |
| **The build failed** | Check that Visual Studio has **Desktop development with C++**. If the message mentions a long path, first run `$env:CARGO_TARGET_DIR = 'C:\t'`. |
| **Pandora is open at that destination** | Click **Quit** and run the script again. |
| **There is not enough free space at the destination** | Free up space or use a larger stick. |

## Development

```powershell
cargo test
```

```powershell
cargo run -- --raiz E:\Pandora --sem-navegador
```

| `Pandora.exe` option | What it does |
|---|---|
| `--raiz <folder>` | uses the models, engine and chats from another folder |
| `--sem-navegador` | shows the address in the terminal instead of opening the window; the program only quits by itself after someone opens and closes the chat |

The code also compiles for Linux, the basis of a future boot mode. Code comments are in Portuguese.

| File | Role |
|---|---|
| `src/main.rs` | Starts, connects the parts and shuts down |
| `src/hardware.rs` | Detects the processor, memory and graphics cards |
| `src/gguf.rs` | Reads the header of the models |
| `src/modelos.rs` | Lists, evaluates and suggests |
| `src/motor.rs` | Starts, switches and watches llama-server |
| `src/conversas.rs` | Saves, lists and deletes chats |
| `src/http.rs` | Minimal HTTP server, only for the local page |
| `src/web.rs` | Routes, key and chat relay |
| `src/idioma.rs` | English or Portuguese |
| `src/plataforma.rs` | What depends on Windows or Linux |
| `ui/` | Interface, no dependencies; `markdown.js` formats the answers and `idioma.js` has the English text |
| `scripts/montar.ps1` | Builds and updates a Pandora folder |
| `licencas/` | Third-party licenses, copied along with the program |

**Changing the text on the screens:** in the code, each phrase appears in Portuguese, inside `frase('...')`, and its English version is in `ui/idioma.js`. Messages that come from the program itself have both versions side by side, in `frase!`. `cargo test` fails if a phrase on the page has no English version.

**Changing the models suggested for download:** copy `catalogo.json` next to `Pandora.exe` and edit it. Each item needs `nome` (name), `arquivo` (file), `tamanho` (size in bytes), `parametros_b` (billions of parameters), `licenca` (license) and `pagina` (page); `ativos_b` is optional, for MoE models. If the file has an error, the built-in list is used.

## Contributing

Bug reports, ideas and pull requests are welcome: open an [issue](https://github.com/Black-Ghost-Corp/pandora/issues), in English or Portuguese. Reports from computers with AMD or Intel Arc cards, or without a graphics card, help a lot.

## License

[Apache 2.0](LICENSE). If you redistribute it, keep the [NOTICE](NOTICE) file as well.

Third-party parts keep their own licenses:

| What | License | Text |
|---|---|---|
| IBM Plex fonts | OFL 1.1 | `ui/fonts/OFL.txt` |
| Rust libraries | MIT, Apache 2.0 and ISC | `licencas/bibliotecas-rust.txt` |
| llama.cpp | MIT | `licencas/llama.cpp.txt` |
| Libraries inside llama.cpp | several, almost all permissive; glslang includes a part generated by Bison, under GPL 3 with the exception that allows this use | `licencas/motor-bibliotecas.txt` |
| Web interface built into llama.cpp, which Pandora does not use | several; the logo is CC BY-NC, with permission to redistribute | `licencas/motor-interface.txt` |
| Microsoft Visual C++ DLLs | Microsoft terms | `licencas/visual-c++.txt` |
| Qwen3.5 models | Apache 2.0 | `licencas/modelos-qwen.txt` |
| Robot, in the program's icon and in the image at the top | CC BY 3.0 | credit below |

The engine and the Visual C++ DLLs are in the ready-made version, not in this repository. The models are in neither: you download them. Other models have their own license, shown in the list.

Icon: retro-futurism robot by Olena Panasovska from <a href="https://thenounproject.com/browse/icons/term/retro-futurism-robot/" target="_blank" title="retro-futurism robot Icons">Noun Project</a> (<a href="https://creativecommons.org/licenses/by/3.0/">CC BY 3.0</a>). In the image at the top, the color and stroke width were changed; the program's icon uses only the head, redrawn.
