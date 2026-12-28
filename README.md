<div align="center">

<img src="assets/rio-skyline.svg" width="100%" alt="rio. Made for vibe coders.">

**rio** is a small programming language for personal apps.<br>
Describe what you need to an AI, save one file, and it runs.

<a href="https://riolang.org/download/"><img src="assets/download.svg" height="54" alt="Download now"></a>

[Website](https://riolang.org/) &nbsp;·&nbsp; [Playground](https://riolang.org/playground/) &nbsp;·&nbsp; [Course](https://riolang.org/course/) &nbsp;·&nbsp; [Docs](https://riolang.org/docs/) &nbsp;·&nbsp; [Examples](https://riolang.org/examples/)

<br>

<img src="assets/demo.gif" width="900" alt="An AI writes a small file from a request, and the app runs: a card is dragged to another stage and a client is searched.">

</div>

## This is a whole app

```text
app "My Clients"
  currency: USD

memory
  list client
    name
    phone
    value
    stage: "Lead" "Talking" "Won"

display
  screen "Pipeline"
    number: "Won" sum(client.value where stage is "Won")
    board: client by stage
      show: name value

  screen "Clients"
    table: client
      show: name phone stage
      search: name
```

- **One file.** No project, no server and no setup.
- **Your data stays with you.** It is encrypted, on your computer, and works offline. Want it online? Add one line, `database: firebase "project", "key"`, and the rest of the code stays the same.
- **Export it** as an `.exe` for Windows, an `.AppImage` for Linux or a site for the web.

## Make your first app

1. Send this to Claude, ChatGPT or another AI:

   ```text
   https://riolang.org/llms-full.txt

   {{ Write here what you want }}
   ```

2. In rio, click **New project**, open the **Code** tab and paste the code you got.
3. Click **Save**. Your app is ready.

Or make it without code: the **Editor** tab has everything you can add on the left, your app in the middle and the settings of the part you click on the right. It writes the same `.rio` file.

## How it works

rio is written in Rust. It reads the `.rio` file, turns it into a tree and runs it, with no build step. See it [under the hood](https://riolang.org/under-the-hood/).

<div align="center"><sub><a href="LICENSE">MIT license</a> · Made by <a href="https://github.com/gustavocoimbradev">Gustavo Coimbra</a></sub></div>
