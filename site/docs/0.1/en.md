# Start

##  | README | Nyx 0.1

A small language for personal apps, made to be written by AI.

You tell Claude, ChatGPT or another AI what you need. It writes **one `.nyx` file**. You double-click the file and the app opens on your computer, with its own window and its own data. There is no project to create, no React or Node to install, no database to set up and nothing to host.

![A client tracker written in Nyx, with its code open beside it](%ROOT%docs/0.1/screenshot.png)

> Nyx is a prototype. It works, but the language is still small and may change.

### Install

Nyx runs on Windows 10 and 11. Open **PowerShell** from the Start menu, paste this line and press Enter:

```powershell
{COMMAND}
```

It doesn't ask for administrator rights. To update Nyx, run the same line again. To remove it, go to Settings → Apps.

### Create an app

You don't run commands or start a project. Copy this to [Claude](https://claude.ai) or another AI that can open links, changing the last part to what you want:

```text
Create an app for me in Nyx, a small language for personal apps.
Read how it works first: https://github.com/gustavocoimbradev/rio/tree/v0.1.0
Then give me a single .nyx file to download.

I want to take care of my house plants. For each plant I need its name,
where it is in the house, how much light it needs (low, medium or high)
and the dates I watered it. Show me which plants I haven't watered in the
last 7 days, and how many plants need water today.
```

Save the file it gives you and double-click it. That's all.

If the AI shows the code instead of a file, paste it into Notepad and save it as `plants.nyx`, choosing "All files" as the type. To change the app later, send the file back and say what should be different. Your data stays.

### Examples

Ready to use, or to send to the AI as a starting point. Open one, press the download button and double-click the file.

| | |
|---|---|
| **Everyday** | [To do](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/todo.nyx) · [Kanban](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/kanban.nyx) · [Notes](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/notes.nyx) · [Shopping list](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/shopping.nyx) · [Chores](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/chores.nyx) · [Habits](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/habits.nyx) |
| **Money** | [My money](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/money.nyx) · [Bills](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/bills.nyx) · [Belongings and warranties](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/belongings.nyx) |
| **Work** | [Clients](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/clients.nyx) · [Projects and hours](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/projects.nyx) · [Appointments](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/appointments.nyx) · [Orders](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/orders.nyx) · [Inventory](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/inventory.nyx) · [Quotes](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/quotes.nyx) · [Invoices](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/invoices.nyx) · [Job search](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/jobs.nyx) |
| **Health and home** | [Health log](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/health.nyx) · [Workouts](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/workouts.nyx) · [Meal plan](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/meals.nyx) · [Recipes](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/recipes.nyx) · [Plants](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/plants.nyx) · [Pets](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/pets.nyx) |
| **Free time** | [Studies](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/studies.nyx) · [Reading list](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/books.nyx) · [Trips](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/trips.nyx) |

### What every app can do

- **Edit this app** (File menu, `Ctrl+E`) opens the code beside the app, with a console to try calculations. The app changes when you save.
- **Create a program to share** makes a `.exe` for people who don't have Nyx. Your data doesn't go with it. Windows may warn them that the publisher is unknown.
- **Save a copy of the data** and **Restore a copy** are for backups and for moving to another computer.
- The **View** menu has light and dark colors and zoom.

Your data stays on your computer, in `%LOCALAPPDATA%\Nyx`, apart from the `.nyx` file.


### The language

This part is for whoever writes the code, usually an AI. It describes everything Nyx has today. If something isn't here, it doesn't exist.

```text
app "My Clients"

data client
  name, phone, value, notes
  stage: Lead, Talking, Won, Lost
  open = stage in (Lead, Talking)
  forgotten = last(notes.date) < today - 14 days

data note
  text, date

total forecast = sum(client.value where open)

screen "Pipeline"
  number: forecast
  board: client by stage

screen "Clients"
  table: client(name, phone, stage)
  search: name
  highlight: forgotten
```

The [examples](https://github.com/gustavocoimbradev/rio/tree/v0.1.0/examples) are complete apps to learn from. [`money.nyx`](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/money.nyx) and [`bills.nyx`](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/examples/bills.nyx) use most of the language.

`:` describes something the person fills in or a part of a screen. `=` is a calculation.

### Rules

- One file, starting with `app "Name"`. It needs at least one `data` and one `screen`.
- Lines inside `data` and `screen` are indented with two spaces. Tabs are not allowed.
- There are no comments.
- Names use lowercase letters without accents, numbers and `_`: `next_visit` is shown as "Next visit". Texts in quotes and options can be in any language.
- These can't be names: `id today days in and or not where by app screen sum count average min max first last`.
- Order doesn't matter. A calculation can use something written further down.

### `data`: what is stored

One `data` for each kind of thing, named in the singular. List its fields separated by commas, on as many lines as you like. The first field is the title of the record. The add, edit and delete forms are made for you.

There are no types to declare. Nyx works out how to show each field:

| Field | How Nyx knows |
|---|---|
| Box to tick | Its options are exactly `no, yes`: `paid: no, yes`. It starts as no |
| Choice | It has options: `stage: Lead, In progress, Won`. The first one is the default |
| List of other records | It is the plural of another `data`: `notes` in `client` holds many `note` |
| Date | The name is or ends in `date`, `birthday` or `deadline`, or it is compared with `today` or another date, used in `month()` or `year()`, or placed in a `calendar`. A field named exactly `date` starts filled with today |
| Number | It is used in `sum` or `average`, multiplied, divided, or it is compared with, added to or subtracted from another number |
| Phone, email | The name is or ends in `phone`, `mobile`, `whatsapp` or `email` |
| Long text | The name is or ends in `text`, `description`, `details` or `comments` |
| Short text | Everything else |

When that isn't enough, say it on a line of its own: `weight: number`. The field may already be in the list above. The words are `text` (always a short text), `number`, `date`, `phone` and `email`. Do this for amounts that no calculation uses, so they are aligned and formatted. There are no currencies: numbers are shown as the computer writes them.

The person can type anything in any field. A sum leaves out what isn't a number and says so.

A `data` can have a single field, like `data watering` with only `date`. A list appears when the person opens the record it belongs to, and that is where its items are added. The plural has to be regular: `s`, `es`, or `y` becoming `ies`.

### `=`: calculations

Inside a `data`, a calculation is about one record. A `total` stands outside, on its own line, and is about everything:

```text
data product
  name, price, quantity, minimum
  worth = price * quantity
  low = quantity <= minimum

total stock_value = sum(product.worth)
total to_buy = count(product where low)
```

| | |
|---|---|
| Math | `+ - * /` and parentheses |
| Compare | `== != < > <= >=` |
| Combine | `and`, `or`, `not` |
| One of several | `stage in (Lead, Talking)` |
| Options | Written as they are: `stage == Won`. In quotes when they have a space or start with a number: `stage == "In progress"` |
| Dates | `today`, `today - 14 days`, `deadline < today + 3 days`. One date minus another gives days |
| Ticked boxes | `paid` and `not paid` |
| Month and year | `month(date) == month(today)` for this month, `year(date) == year(today)` for this year |
| Functions | `sum`, `count`, `average`, `min`, `max`, `first`, `last` |

A calculation can use other calculations, and totals can use other totals: `total balance = income - spent`. The sum of nothing is 0.

Functions look at many records:

- `sum(client.value)` uses every client. Inside `data client`, `count(notes)` uses only the notes of that client.
- `where` filters: `count(client where stage == Won)`. The filter uses names from the records being counted.
- Only `count` works without a field. The others need one, like `last(notes.date)`.
- `first` and `last` give the smallest and the greatest value, so for dates they are the oldest and the newest.
- Inside a record, the filter works on its own list: `count(lessons where done and date > today - 14 days)`. From outside, use the singular to reach the items of every record: `sum(payment.amount)`.

When adding or subtracting, an empty number counts as 0. When multiplying, dividing or counting days, the result is empty too.

An empty value makes any `<` or `>` comparison false. To include records with nothing filled in, say so: `count(notes) == 0 or last(notes.date) < today - 14 days`.

### `screen`: what is shown

Each `screen "Title"` is a tab. Its parts appear from top to bottom:

| Part | What it does |
|---|---|
| `number: forecast` | Shows a `total` in large type. Numbers in a row stand side by side |
| `chart: sum(entry.amount) by category` | One bar for each category. Works with any function, and by a field, a calculation, `month(date)` or `year(date)`. Filter inside the function: `count(entry where paid) by month(date)`. Charts in a row stand side by side |
| `table: client(name, stage, open)` | A list of records. Boxes can be ticked right there |
| `cards: note(title, text)` | The same records as cards. Good for notes, recipes and anything with long text |
| `board: client(name, value) by stage` | Columns of cards to drag between. `stage` must be a choice |
| `calendar: bill(name, amount) by due_date` | A month, with each record on its day. Shows the first two names in the parentheses |

The parentheses say what to show, fields or calculations, and the first one is the title. Without them, every field is shown.

`table`, `cards`, `board` and `calendar` can show only some records: `table: bill(name, amount) where not paid`. These lines go right after them:

| Line | What it does |
|---|---|
| `sort: due_date` | Orders by a field or calculation. `sort: amount down` puts the greatest first. Options go in alphabetical order, and what is empty goes last |
| `search: name, phone` | A search box for those fields. Only for `table` and `cards` |
| `highlight: late` | Marks the records where a calculation is true, with its name as a label. Only for `table` and `cards` |

All of them already have a button to add records, and a record opens when clicked. A `data` that only exists inside another one, like `note`, doesn't need a screen.

On a screen, an item of a list can't show which record it belongs to, and one added there belongs to none. So when the person wants, say, the lessons of all students in a calendar, don't make a list: give `lesson` its own `student` field to type the name in, and use `calendar: lesson(student, time) by date`.

### What Nyx doesn't have yet

Images and files, colors and layout choices, other kinds of chart, currencies, repeating events, reminders, printing, joining texts, conditions like `if`, reading a record's owner from inside a list, links between records other than lists, logins and internet access. If a request needs one of these, do the closest thing Nyx can do and tell the person what was left out.

### Check a file

If you can run commands on the computer, this shows the first mistake with its line, or a summary of the app:

```powershell
& "$env:LOCALAPPDATA\Programs\Nyx\nyx.exe" check plants.nyx
```


### Building Nyx

Nyx is a single Rust program with SQLite inside. The Windows version is built from Linux with `mingw-w64`:

```sh
cargo test
cargo build --release --target x86_64-pc-windows-gnu
```

On Linux and macOS, `cargo run -- examples/clients.nyx` opens the app in the browser.

The program includes Microsoft's WebView2 loader, under [its own license](https://github.com/gustavocoimbradev/rio/blob/v0.1.0/assets/windows/WebView2Loader-LICENSE.txt).

Nyx is named after a tuxedo cat, who is also its mascot.
