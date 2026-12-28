<div align="center">

<img src="assets/rio-skyline.svg" width="100%" alt="rio. Made for vibe coders.">

**rio** is a small programming language for personal apps.<br>
Describe what you need to an AI, save one file, and it runs.

<a href="https://gustavocoimbradev.github.io/rio/download/"><img src="assets/download.svg" height="54" alt="Download now"></a>

[Website](https://gustavocoimbradev.github.io/rio/) &nbsp;·&nbsp; [Playground](https://gustavocoimbradev.github.io/rio/playground/) &nbsp;·&nbsp; [Course](https://gustavocoimbradev.github.io/rio/course/) &nbsp;·&nbsp; [Docs](https://gustavocoimbradev.github.io/rio/docs/) &nbsp;·&nbsp; [Examples](https://gustavocoimbradev.github.io/rio/examples/)

<br>

<img src="assets/demo.gif" width="900" alt="An AI writes a small file from a request, and the app runs: a card is dragged to another stage and a client is searched.">

</div>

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

- **One file.** No project, no server and no setup.
- **Your data stays with you.** It is encrypted, on your computer, and works offline. Want it online? Add one line, `database: firebase "project", "key"`, and the rest of the code stays the same.
- **Export it** as an `.exe` for Windows, an `.AppImage` for Linux or a site for the web.

## Make your first app

1. Send this to Claude, ChatGPT or another AI:

   ```text
   https://gustavocoimbradev.github.io/rio/llms-full.txt

   {{ Write here what you want }}
   ```

2. In rio, click **New project** and paste the code you got.
3. Click **Save**. Your app is ready.

## How it works

rio is written in Rust. It reads the `.rio` file, turns it into a tree and runs it, with no build step. See it [under the hood](https://gustavocoimbradev.github.io/rio/under-the-hood/).

<div align="center"><sub><a href="LICENSE">MIT license</a> · Made by <a href="https://github.com/gustavocoimbradev">Gustavo Coimbra</a></sub></div>
