<div align="center">

<img src="assets/banner.svg" width="100%" alt="Nyx. Made for vibe coders.">

### Your ideas, running as apps.

A CRM, a budget, a planner, that tool nobody sells.<br>
Describe it to an AI, save one file, double-click. Done.

<a href="https://github.com/gustavocoimbradev/nyx/releases/latest/download/nyx.exe"><img src="assets/download.svg" height="54" alt="Download for Windows"></a>

**[Try it in the browser](https://gustavocoimbradev.github.io/nyx/playground/)** &nbsp;·&nbsp; [Website](https://gustavocoimbradev.github.io/nyx/) &nbsp;·&nbsp; [Docs](https://gustavocoimbradev.github.io/nyx/docs/) &nbsp;·&nbsp; [Components](https://gustavocoimbradev.github.io/nyx/components/) &nbsp;·&nbsp; [Examples](https://gustavocoimbradev.github.io/nyx/examples/)

<sub>Free and open source · Windows 10 and 11 · No administrator rights needed</sub>

</div>

## Why Nyx

| | |
|---|---|
| 💬 **You say it, AI writes it** | The language was made for AI to write and for you to read. |
| 📄 **One file, one app** | No project to set up, no database, no hosting, no subscription. |
| 🔒 **Your data is yours** | Encrypted, on your computer, and it works offline. |
| ⚡ **Live editor** | Change the code and see the app change as you type. |
| 🎁 **Share it as a program** | Turn your app into an `.exe` and send it to anyone. |
| 👥 **Accounts, when you need them** | Login, private screens and permissions. Firebase and Supabase with one line. |
| 🧩 **Room to grow** | Any layout, calculations, pictures, videos, online services, even its own API. |

## Install

**With the installer:** [download `nyx.exe`](https://github.com/gustavocoimbradev/nyx/releases/latest/download/nyx.exe), open it and click **Install**.

**Or with one command:** open PowerShell, paste this and press Enter.

```powershell
irm https://raw.githubusercontent.com/gustavocoimbradev/nyx/main/install.ps1 | iex
```

<sub>Nyx isn't digitally signed yet, so Windows may show a warning.</sub>

## Make your first app

**1.** Send this to Claude, ChatGPT or another AI:

```text
https://gustavocoimbradev.github.io/nyx/llms-full.txt

{{ Write here what you want }}
```

**2.** In Nyx, click **New project** and paste the code you got.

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

**[See 39 ready-made apps](https://gustavocoimbradev.github.io/nyx/examples/)** &nbsp;·&nbsp; **[Read the docs](https://gustavocoimbradev.github.io/nyx/docs/)**

</div>

<div align="center"><sub>Open source under the <a href="LICENSE">MIT license</a>. Made by <a href="https://github.com/gustavocoimbradev">Gustavo Coimbra</a>.</sub></div>
