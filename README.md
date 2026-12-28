<div align="center">

<img src="assets/rio-skyline.svg" width="100%" alt="rio. Made for vibe coders.">

### Your ideas, running as apps.

**rio lang** is a small programming language for personal apps.<br>
A CRM, a budget, a planner, that tool nobody sells.<br>
Describe it to an AI, save one file, double-click. Done.

<a href="https://github.com/gustavocoimbradev/rio/releases/latest/download/rio.exe"><img src="assets/download.svg" height="54" alt="Download for Windows"></a>

**[Try it in the browser](https://gustavocoimbradev.github.io/rio/playground/)** &nbsp;·&nbsp; [Website](https://gustavocoimbradev.github.io/rio/) &nbsp;·&nbsp; [Docs](https://gustavocoimbradev.github.io/rio/docs/) &nbsp;·&nbsp; [Components](https://gustavocoimbradev.github.io/rio/components/) &nbsp;·&nbsp; [Examples](https://gustavocoimbradev.github.io/rio/examples/)

<sub>Free and open source · Windows and Linux · No administrator rights needed</sub>

</div>

## Why rio

| | |
|---|---|
| 💬 **You say it, AI writes it** | The language was made for AI to write and for you to read. |
| 📄 **One file, one app** | No project to set up, no database, no hosting, no subscription. |
| 🔒 **Your data is yours** | Encrypted, on your computer, and it works offline. |
| ⚡ **Live editor** | Change the code and see the app change as you type. |
| 🎁 **Export it anywhere** | An `.exe` for Windows, a program for Linux, or a site for the web, with a page for each screen. With your icon. |
| 👥 **Accounts, when you need them** | Login, private screens and permissions. Firebase and Supabase with one line. |
| 🌐 **Landing pages too** | A single HTML file, or a page for each screen. Ready for Vercel, Netlify or GitHub Pages. |
| 🧩 **Room to grow** | Any layout, calculations, pictures, videos, online services, even its own API. |

## Install

**Windows, with the installer:** [download `rio.exe`](https://github.com/gustavocoimbradev/rio/releases/latest/download/rio.exe), open it and click **Install**.

**Windows, with one command:** open PowerShell, paste this and press Enter.

```powershell
irm https://raw.githubusercontent.com/gustavocoimbradev/rio/main/install.ps1 | iex
```

**Linux:** paste this in the terminal.

```bash
curl -fsSL https://raw.githubusercontent.com/gustavocoimbradev/rio/main/install.sh | sh
```

<sub>rio isn't digitally signed yet, so Windows may show a warning.</sub>

## Make your first app

**1.** Send this to Claude, ChatGPT or another AI:

```text
https://gustavocoimbradev.github.io/rio/llms-full.txt

{{ Write here what you want }}
```

**2.** In rio, click **New project** and paste the code you got.

**3.** Click **Save**. Your app is ready.

## This is a whole app

```text
app "My Clients"
  currency: USD

data client
  name, phone, value
  stage: Lead, Talking, Won

screen "Pipeline"
  number: "Won", sum(client.value where stage == Won)
  board: client(name, value) by stage

screen "Clients"
  table: client(name, phone, stage)
  search: name
```

A board to drag cards, a list with search, forms, totals and encrypted data, in 11 lines.

<div align="center">

**[See 42 ready-made apps](https://gustavocoimbradev.github.io/rio/examples/)** &nbsp;·&nbsp; **[Read the docs](https://gustavocoimbradev.github.io/rio/docs/)**

</div>

<div align="center"><sub>Open source under the <a href="LICENSE">MIT license</a>. Made by <a href="https://github.com/gustavocoimbradev">Gustavo Coimbra</a>.</sub></div>
