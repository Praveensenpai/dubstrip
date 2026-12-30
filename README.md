<div align="center">

# dubstrip

**Removes extra dubbed audio tracks from movies and shows while keeping the original native language intact.**

[![Download Latest](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/dubstrip/releases/latest)
[![Quick Start](https://img.shields.io/badge/Quick_Start-Install-a6e3a1?style=for-the-badge&logo=linux&logoColor=1e1e2e)](#quick-start)
[![Usage](https://img.shields.io/badge/Usage-Commands-cba6f7?style=for-the-badge&logo=gnubash&logoColor=1e1e2e)](#usage)
[![Report Issue](https://img.shields.io/badge/Support-Issues-f38ba8?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/dubstrip/issues)

![Release](https://img.shields.io/github/v/release/Praveensenpai/dubstrip?style=flat-square&color=cba6f7)
![Platform](https://img.shields.io/badge/Platform-Linux-FCC624?style=flat-square&logo=linux&logoColor=black)
![License](https://img.shields.io/badge/License-MIT-89b4fa?style=flat-square)

</div>

---

## <img src="https://api.iconify.design/lucide/monitor.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Showcase

<div align="center">
  <img src="assets/showcase.png" alt="dubstrip showcase" width="820" />
</div>

---

## <img src="https://api.iconify.design/lucide/sparkles.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/languages.svg?color=%2389b4fa" width="16" height="16" /> | **Keeps Original Audio** | Detects each movie's native language instead of using fixed language rules. |
| <img src="https://api.iconify.design/lucide/zap.svg?color=%23f9e2af" width="16" height="16" /> | **No Re-Encoding** | Copies video, subtitles, and kept audio cleanly in seconds with zero quality loss. |
| <img src="https://api.iconify.design/lucide/shield-check.svg?color=%23a6e3a1" width="16" height="16" /> | **Verified Swap** | Checks video, audio, subtitles, and duration before replacing any file. |
| <img src="https://api.iconify.design/lucide/lock.svg?color=%23cba6f7" width="16" height="16" /> | **Skips Active Downloads** | Leaves unfinished or locked files untouched until they finish writing. |

---

## <img src="https://api.iconify.design/lucide/download.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" /> Quick Start

Requires `ffmpeg` and `mkvtoolnix`.

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/dubstrip/main/install.sh | bash
```

Update anytime:

```bash
dubstrip update
```

<details>
<summary>Build from source</summary>

```bash
git clone https://github.com/Praveensenpai/dubstrip.git
cd dubstrip && cargo build --release
install -Dm 755 target/release/dubstrip ~/.local/bin/dubstrip
```

</details>

---

## <img src="https://api.iconify.design/lucide/terminal.svg?color=%23a6e3a1" width="18" height="18" align="absmiddle" /> Usage

```bash
dubstrip inspect movie.mkv              # Preview tracks without changes
dubstrip strip --dry-run movie.mkv      # Preview space saved
dubstrip strip movie.mkv                # Confirm and strip extra dubs
dubstrip sweep --dry-run ~/Movies       # Preview an entire folder
```

---

## License

MIT License · [Praveensenpai](https://github.com/Praveensenpai)
