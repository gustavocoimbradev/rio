# Start

##  | Get started | Get started with Nyx

Nyx is a small language for personal apps. An app is one `.nyx` file: you describe what you keep and what you want to see, and Nyx makes the window, the forms and the encrypted data.

### 1. Install Nyx

Nyx runs on Windows 10 and 11. [Download the installer]({SETUP}), open it and click **Install**. It doesn't ask for administrator rights.

Or open PowerShell, paste this and press Enter:

```
{COMMAND}
```

Nyx isn't digitally signed yet, so Windows may show a warning. Not ready to install? [Try it in the browser](playground).

### 2. Ask an AI for an app

Send this to Claude, ChatGPT, Gemini or another AI. The link teaches it the whole language.

```
{HOME}llms-full.txt

Make a Nyx app to track my plants: when I watered each one and which are thirsty today.
```

### 3. Open it

In Nyx, click **New project**, paste the code and click **Save**. Or save it as a file, like `plants.nyx`, and double-click it.

### Read your first app

You don't have to write Nyx to use it, but it was made to be read. This is the smallest app:

```text
app "Hello"

screen "Home"
  text: "Hello World"
```

And this one keeps clients, shows a board to drag them through the sales, adds up the forecast and marks who was forgotten:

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

Each line says what there is, never how to do it. The forms to add and edit, the search and the drag come by themselves.

## rules | Rules of the file | Nyx syntax: the rules of a .nyx file

The syntax of Nyx in one page: blocks, indentation, names, texts and the settings of an app.

- The file starts with `app "Name"` and has at least one `screen`. Everything else is optional.
- What belongs to a line is indented under it with two spaces. Tabs are not allowed.
- There are no comments.
- Names use lowercase letters, numbers and `_`: `next_visit` is shown as "Next visit". Texts in quotes can be in any language.
- These can't be names: `id today now days in and or not where by app screen empty yes no true false if then else for while return this with as`.
- The order of the blocks doesn't matter. Something can be used before the line that creates it.
- A text goes in quotes: `"Hi"`. Inside it, `\"` is a quote and `\n` a new line. A text of many lines goes between `"""` and `"""`.
- Brackets can span lines, so a long list, map or call can be broken after any comma.

The blocks that can start a line with no indentation:

| Block | What it is |
|---|---|
| `app "Name"` | The name, and under it the settings of the app |
| `data client` | A kind of record that is stored |
| `total forecast = ...` | A calculation about everything |
| `state search = ""` | A value of the screen, kept while the app is open |
| `function name(a, b)` | A calculation with steps, that gives a value |
| `action name(a, b)` | Steps that change something |
| `screen "Name"` | What is shown |
| `style name` and `theme` | How things look |
| `route GET /path` | An address of the app's own API |
| `every 10 minutes` | Something done from time to time |

Settings go under `app`, each on its own line, and all are optional:

```text
app "Shop"
  currency: USD
  connects: api.example.com, *.example.org
  secrets: service_key
  api: 8080
```

# Data

## data | Data | Data in Nyx: records, fields and links

How to store records in Nyx: fields without types, choices, dates, money, pictures and links between records.

One `data` for each kind of thing, named in the singular. List its fields separated by commas, on as many lines as you like. The first field is the title of the record. The forms to add, edit and delete are made for you.

There are no types to declare. Nyx works out what each field is:

| Field | How Nyx knows |
|---|---|
| Box to tick | Its options are exactly `no, yes`: `paid: no, yes` |
| Choice | It has options: `stage: Lead, In progress, Won`. The first one is the default |
| One record of another data | It has the name of that data: `company` in `person`. Or say it: `seller: one person` |
| List of other records | It is the plural of another data: `notes` in `client` holds many `note`. When the plural isn't regular, say it: `staff: many person` |
| Date | The name is or ends in `date`, `birthday` or `deadline`, or it is compared with `today` or another date. A field named exactly `date` starts filled with today |
| Number | It is used in `sum` or `average`, multiplied, divided, or compared with a number |
| Money | A number named like `price`, `value`, `amount`, `cost`, `salary`, `budget`, `fee` or `balance`, when the app has a `currency` |
| Phone, email | The name is or ends in `phone`, `mobile`, `whatsapp` or `email` |
| Long text | The name is or ends in `text`, `description`, `details` or `comments` |
| Picture, video, sound, file | The name is or ends in `photo`, `image`, `picture`, `logo`, `video`, `audio`, `file`, `attachment` or `document`. They are kept inside the encrypted data |
| Short text | Everything else |

When that isn't enough, say it on a line of its own: `weight: number`. The words are `text`, `long_text`, `number`, `money`, `date`, `phone`, `email`, `image`, `video`, `audio`, `file`, `one <data>` and `many <data>`.

Records link in two ways, and both can be used together:

```text
data company
  name
  people, deals
  open_value = sum(deals.value where open)

data person
  name, email
  company: one company

data deal
  title, value
  company: one company
  stage: New, Won, Lost
  open = stage == New
```

`company` in `person` is chosen from a list in the form. From a person, `company.name` reaches the company. From a company, `people` and `deals` are the records that point to it. A list with no field pointing back, like `notes` in the first example, is filled in from inside the record it belongs to.

The person can type anything in any field. A sum leaves out what isn't a number and says so.

## calculations | Calculations | Calculations in Nyx: formulas, totals and functions

Formulas, sums, filters, dates and every function of the Nyx language, with examples.

Inside a `data`, a calculation is about one record. A `total` stands outside and is about everything:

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
| Math | `+ - * /`, `%` for the rest of a division, and parentheses |
| Compare | `== != < > <= >=` |
| Combine | `and`, `or`, `not` |
| One of several | `stage in (Lead, Talking)`, or `x in list` |
| Choose | `if late then "Late" else "On time"` |
| Options | Written as they are: `stage == Won`. In quotes when they have a space: `stage == "In progress"` |
| Texts | `+` joins: `"Hi " + name`. Numbers and dates join too. Two numbers are added, even when they were typed as text |
| Dates | `today`, `now`, `today - 14 days`. One date minus another gives days |
| Yes and no | `yes`, `no`, `paid`, `not paid` |
| Nothing | `empty`. Use `not x` to ask whether something is empty |
| Lists | `[1, 2, 3]`, `list[0]` is the first item and `list[-1]` the last |
| Named values | `{name: "Ana", age: 30}`, read with `person.name` or `person["name"]` |
| Records | `client where stage == Won sort name limit 10`. Add `down` to sort from the greatest: `sort value down` |
| Over many | `sum`, `count`, `average`, `min`, `max`, `first`, `last` |

How the functions over many records work:

- `sum(client.value)` uses every client. Inside `data client`, `count(notes)` uses only the notes of that client.
- `where` filters: `count(client where stage == Won)`, `sum(deals.value where open)`. The filter uses names of the records being looked at.
- Only `count` works without a field. The others need one: `last(notes.date)`.
- `first` and `last` give the smallest and the greatest value, so for dates they are the oldest and the newest.
- They work on lists too: `sum([1, 2, 3])`.

When adding or subtracting, an empty number counts as 0. When multiplying or dividing, the result is empty too. An empty value makes any `<` or `>` comparison false. To include records with nothing filled in, say so: `count(notes) == 0 or last(notes.date) < today - 14 days`.

Other functions:

| | |
|---|---|
| Numbers | `round(x)`, `round(x, 2)`, `floor`, `ceil`, `abs`, `sqrt`, `power(x, y)`, `min(a, b)`, `max(a, b)`, `random()` from 0 to 1, `random(6)` from 1 to 6, `number("12,50")` |
| Texts | `upper`, `lower`, `trim`, `length`, `contains(text, part)`, `starts_with`, `ends_with`, `replace(text, old, new)`, `split(text, ",")`, `join(list, ", ")`, `slice(text, 0, 10)`, `text(x)` |
| Lists | `length`, `append(list, item)`, `slice(list, 0, 3)`, `reverse`, `unique`, `contains(list, item)`, `range(5)` is 1 to 5, `range(0, 10, 2)` |
| Named values | `keys(x)`, `values(x)` |
| Records | `find(client, 12)` gives the client with that `id`. Every record has an `id` |
| Dates | `day(date)`, `weekday(date)` like `monday`, `month(date)` like `2027-01` and `year(date)`, so `month(date) == month(today)` is this month. `date("2027-01-31")`, `minutes_between(a, b)`, `format(now, "DD/MM/YYYY HH:mm")` |
| Showing | `money(x)` in the currency of the app, `format(x, 2)` with two decimals |
| Formats | `json(x)`, `parse_json(text)`, `csv(list)`, `parse_csv(text)`, `url_encode`, `base64`, `from_base64` |
| Safety | `sha256(text)`, `hmac_sha256(key, text)`, `uuid()`, `hash_password(text)`, `check_password(text, hash)` |

# Screens

## screens | Screens | Screens in Nyx: tables, boards, forms and more

Everything a screen can show in Nyx: tables, boards, calendars, charts, forms, inputs, layouts and dialogs.

Each `screen "Name"` is a tab. `screen "Details" hidden` has no tab and is opened with `go`. Its parts appear from top to bottom:

| Part | What it does |
|---|---|
| `title: "Hi"`, `subtitle:`, `text:` | Texts. Any calculation works: `text: "Total: " + money(sum(sale.worth))` |
| `code: value` | Text exactly as it is, in a fixed-width font. Lists and named values are shown as JSON |
| `image: "logo.png"`, `video:`, `audio:` | A file next to the `.nyx`, a field of a record or an `https` address |
| `link: "Site" to "https://example.com"` | A link to an address, or to a screen: `link: "Back" to "Home"` |
| `button: "Save" do save()` | Runs an action. Many steps go indented below it instead of `do` |
| `input: search, "Search"` | A field that fills a state. The text after the comma is the hint |
| `area: draft, "Message"` | The same, with many lines |
| `check: only_open, "Only open"` | A box that turns a state into `yes` or `no` |
| `select: city from ["Rio", "Lisbon"]` | A choice from a list, or from records: `select: chosen from client` |
| `upload: document` | Lets the person choose a file. `read_file(document)` gives its text |
| `row`, `column`, `box`, `grid: 3` | Hold other parts, indented below: side by side, stacked, in a card, in columns |
| `divider`, `space` | A line, and an empty space that pushes what comes after it to the end |
| `dialog: adding, "New client"` | A window over the screen, open while the state is true |
| `form: client` | The form to add a record. `form: selected` edits one |
| `if`, `else if`, `else` | Show parts only in some cases |
| `for c in client` | Repeats parts for each item of a list |
| `number: "Open", count(task where not done)` | A value in large type. `number: forecast` shows a `total` |
| `chart: sum(entry.amount) by category` | One bar for each group: a field, a calculation, `month(date)` or `year(date)` |
| `table: client(name, stage)` | Records in rows. Boxes can be ticked right there |
| `cards: note(title, text)` | The same records as cards |
| `board: deal(title, value) by stage` | Columns of cards to drag between. `stage` must be a choice |
| `calendar: bill(name, amount) by due_date` | A month, with each record on its day |

`input`, `area`, `check`, `select` and `upload` need a `state`. With `do`, an `input` runs it when Enter is pressed, and `check`, `select` and `upload` when they change. Any part can have `do`, which makes it clickable: `box do choose(c)`.

`table`, `cards`, `board` and `calendar` already have the button to add and open the record when clicked. The parentheses say what to show, and the first one is the title. They can show only some records, `table: bill(name, amount) where not paid`, and these lines can come right after them:

| Line | What it does |
|---|---|
| `sort: due_date` | Orders by a field or calculation. `sort: amount down` puts the greatest first |
| `search: name, phone` | A search box for those fields. For `table` and `cards` |
| `highlight: late` | Marks the records where a calculation is true. For `table` and `cards` |
| `click: choose` | Runs an action with the record, instead of opening its form |

`table` and `cards` also show any list of named values, like the answer of a service: `table: answer.items(name, price)`, or `table: next_days()` with a function.

```text
app "Tasks"

data task
  title, due_date
  done: no, yes

state adding = no
state only_open = yes
state chosen = empty

action choose(t)
  chosen = t

screen "Tasks"
  row
    title: "Tasks"
    space
    check: only_open, "Only open"
    button: "New task" do adding = yes
  for t in task where not only_open or not done sort due_date
    box do choose(t)
      row
        text: t.title with weight: 600
        space
        text: if t.done then "Done" else t.due_date with color: muted
  if chosen
    form: chosen
  dialog: adding, "New task"
    form: task
```

## styling | Styling | Styling in Nyx: themes, styles and any CSS

Change how an app looks: themes, named styles, light and dark, hover, phones and any CSS property.

With nothing said, every app has the same clean look, in light and dark. To change it, any part can end with `as` and the names of styles, `with` and settings, and `do`, in this order:

```text
box as card, selected if chosen == c with padding: 20, hover_shadow: yes do choose(c)
```

A setting is **any CSS property**, written with `_` in place of `-`: `display`, `position`, `top`, `grid_template_columns`, `grid_column`, `flex_direction`, `justify_content`, `z_index`, `transform`, `transition`, `overflow`, `background`, `aspect_ratio` and so on. So any layout that CSS can make is possible: flexbox, grid, fixed or absolute positions, layers.

- A number is in pixels: `padding: 20`. Several values: `padding: 10 20`, `border: 1px solid line`. Other units as in CSS: `width: 50%`, `height: 100vh`, `gap: 1.5rem`.
- Simple words need no quotes: `position: absolute`, `justify: space-between`. Anything with parentheses or commas goes in quotes: `background: "linear-gradient(120deg, #5b4bdb, #ff8a5c)"`.
- Colors are `#hex`, CSS names, or the colors of the app, which follow light and dark: `accent`, `panel`, `page`, `ink`, `muted`, `line`, `danger`, `highlight`.
- A value can be calculated: `color: if late then danger else ink`, `width: progress + "%"`.
- A prefix says when: `hover_`, `focus_`, `active_`, `dark_` for the dark look, and `phone_` for narrow windows: `phone_columns: "1fr"`.
- Shorter names for the common ones: `size` (font size), `weight`, `bold: yes`, `italic: yes`, `radius`, `shadow: yes`, `align`, `justify`, `grow: 1`, `wrap: yes`, `direction: column`, `columns: 3` or `columns: "200px 1fr"`, `rows`, `scroll: yes`.

A `style` gives a name to settings, to use in many places. `theme` changes the whole app. A `screen` takes settings too:

```text
app "Pretty"

theme
  accent: #5b4bdb
  background: #f7f6ff
  font: "Georgia, serif"
  radius: 14
  tabs: side

style card
  padding: 24
  background: panel
  border: 1px solid line
  transition: "transform .15s"
  hover_transform: "translateY(-4px)"

style badge
  position: absolute
  top: -10
  right: 16
  padding: 2 10
  radius: 20
  background: accent
  color: white
  size: 12

screen "Home" with max_width: 960, margin: 0 auto
  grid with columns: "2fr 1fr", gap: 16, phone_columns: "1fr"
    box as card with position: relative
      text: "New" as badge
      subtitle: "Wide"
    box as card
      subtitle: "Narrow"
  row with justify: space-between, align: center
    text: "Left"
    text: "Right"
```

`theme` settings: `accent`, `background`, `panel`, `text`, `muted`, `line`, `danger`, `highlight`, `button`, `button_text`, `radius`, `font`, `size`, `width` (the most the content can be wide), `mode` (`light` or `dark`, to allow only one) and `tabs` (`top`, `side` or `hidden`).

A font, picture, video or sound can be a file next to the `.nyx`, named in quotes: `font: "Inter.woff2"`, `image: "logo.png"`, `background: "paper.jpg"`. These files go inside the program when the app is shared.

# Logic

## logic | Logic | Logic in Nyx: state, functions and actions

States, functions and actions in Nyx: conditions, loops, adding and changing records, and handling problems.

A `state` is a value the screen keeps while the app is open: what is typed in a search, which record is selected, whether a dialog is open. It is not saved.

A `function` calculates with steps and gives a value with `return`. An `action` does things: only actions, buttons, routes and `every` can change states and records.

```text
app "Shop"
  currency: USD

data product
  name, price, stock

data sale
  product: one product
  quantity: number
  worth = product.price * quantity

state message = ""

function discount(total)
  if total >= 500
    return 0.1
  else if total >= 100
    return 0.05
  return 0

action sell(item, quantity)
  if item.stock < quantity
    stop "Only " + item.stock + " left."
  item.stock -= quantity
  add sale(product: item, quantity: quantity)
  message = "Sold " + quantity + " of " + item.name

screen "Shop"
  text: message
  for p in product where stock > 0
    row
      text: p.name + ", " + money(p.price * (1 - discount(p.price)))
      button: "Sell one" do sell(p, 1)
  table: product
```

The steps:

| Step | What it does |
|---|---|
| `total = 0` | Gives a name to a value, or changes a state. `+= -= *= /=` work too |
| `item.stock = 5` | Changes a field of a record, or a value inside a named value |
| `if` / `else if` / `else` | Conditions, with the steps indented below |
| `for item in list` | Repeats for each item. Works with records, lists and `range` |
| `while x > 0` | Repeats while it is true |
| `break`, `continue` | Leave the repetition, or go to its next turn |
| `return value` | Ends and gives the value |
| `try` / `otherwise problem` | If something under `try` goes wrong, runs what is under `otherwise`. `problem` is the message |
| `add sale(quantity: 2)` | Creates a record and gives it: `s = add sale(quantity: 2)`. To put it in a list of another record, name the owner: `add note(text: "Hi", client: c)` |
| `delete record` | Deletes a record, or each one of a list |
| `show "Saved"` | A short message at the bottom of the window |
| `stop "Fill in the name."` | Stops and shows the message as a problem |
| `go "Clients"` | Opens another screen |
| `open record`, `open new client(name: "Ana")` | Opens the form of a record, or of a new one |
| `log value` | Writes a note under the code, in Code |
| `copy(text)`, `save_file("list.csv", text)`, `wait(2)` | Copies a text, saves a file where the person chooses, waits some seconds |

Functions can call themselves. One that never ends is stopped.

# People and internet

## services | Online services | Using APIs in Nyx: requests, keys and Claude

Talk to services on the internet from a Nyx app: permissions, encrypted keys, requests, and an example with Claude.

An app only talks to the addresses listed in `connects`, and the person is asked to allow them the first time. Keys and passwords of services are never written in the code: name them in `secrets`, and Nyx asks the person for them, keeps them encrypted and never shows them again.

```text
app "Rates"
  connects: api.frankfurter.app

state rates = empty

action load()
  answer = get("https://api.frankfurter.app/latest", query: {from: "USD"})
  rates = answer.rates

screen "Rates"
  button: "Load" do load()
  if rates
    for name in keys(rates)
      text: name + ": " + rates[name]
```

- `get`, `post`, `put`, `patch` and `remove` (for DELETE) take the address and, by name, any of: `query: {…}`, `headers: {…}`, `body:` (a named value or list is sent as JSON, a text as it is), `form: {…}`, `timeout:` in seconds (60 unless said, 600 at most).
- The answer is already read: JSON becomes named values and lists, so `answer.items[0].name` works. A picture, sound, video or PDF becomes a file that `image:` can show and a field can keep.
- When the service answers with a problem (400 or more), the action stops and shows what the service said. To deal with it yourself, use `try`, or add `full: yes` to get `{status, headers, body}` and no stop.
- Only `https` addresses work, except for `localhost`. In `connects`, `*.example.com` allows every address ending in it, and a port has to be said: `localhost:3000`.
- Secrets work only inside actions, routes and `every`. Joining one to a text keeps it secret: `"Bearer " + service_key`.

Calling Claude, as in [`assistant.nyx`](https://github.com/gustavocoimbradev/rio/blob/v0.3.5/examples/assistant.nyx):

```text
app "Ask Claude"
  connects: api.anthropic.com
  secrets: claude_key

state question = ""
state said = ""

action ask()
  answer = post("https://api.anthropic.com/v1/messages",
    timeout: 600,
    headers: {"x-api-key": claude_key, "anthropic-version": "2023-06-01"},
    body: {
      model: "claude-opus-5-6",
      max_tokens: 16000,
      messages: [{role: "user", content: question}]
    })
  said = ""
  for block in answer.content
    if block.type == "text"
      said += block.text

screen "Ask"
  area: question, "Your question" do ask()
  button: "Ask" do ask()
  text: said with white_space: pre-wrap
```

## api | API and timers | Make an API with Nyx, and run things on a timer

Turn an app into an API for other programs, with routes, keys and webhooks, and do things from time to time.

### Being an API

With `api` and a port under `app`, the app answers other programs while it is open. Each `route` is an address:

```text
app "Stock API"
  api: 8080

data product
  name, quantity

route GET /status public
  return {products: count(product)}

route GET /products
  return product where quantity > 0 sort name

route GET /products/:id
  item = find(product, number(id))
  if not item
    return reply(404, {error: "There is no product " + id})
  return item

route POST /products
  if not request.body.name
    stop "Send a name."
  return reply(201, add product(name: request.body.name, quantity: number(request.body.quantity)))

route DELETE /products/:id
  delete find(product, number(id))

screen "Stock"
  table: product
```

- The methods are `GET`, `POST`, `PUT`, `PATCH` and `DELETE`. A part of the address starting with `:` is a name with what came there, always as text.
- `request` has `method`, `path`, `query`, `headers` (names in lowercase), `body` (JSON or a form, already read), `text` (the body as it came) and `ip`.
- What is returned goes as JSON, and records go with all their fields. A text goes as plain text. Nothing gives 204. `reply(status, value, headers)` chooses the status. `stop "…"` answers 400 with the message. A problem in the code answers 500 without details, which go to the console.
- **Every route needs the key of the app**, sent as `Authorization: Bearer KEY` or `X-Api-Key: KEY`. The person sees and renews it in File, API key. Only routes marked `public` work without it: use that for health checks and for webhooks, and check their signature, as [`whatsapp.nyx`](https://github.com/gustavocoimbradev/rio/blob/v0.3.5/examples/whatsapp.nyx) does with `hmac_sha256`.
- The API only answers this computer. `api: 8080 open to network` lets other computers in the same network reach it, if the person allows. For the internet, the person needs a tunnel or a server in front, which also gives it `https`.
- A request can have up to 20 MB, and one address can make 600 requests a minute.

### `every`: from time to time

```text
every 30 minutes
  for b in bill where not paid and due_date == today
    show b.name + " is due today"
```

The units are `seconds`, `minutes`, `hours` and `days`. It runs while the app is open, with the same steps as an action.

# Share

## limits | What is ready, and limits | What Nyx does by itself, and what it doesn't do

Encryption, backups and passwords are already there. This is what Nyx does on its own, and what it leaves out.

### What Nyx does on its own

Don't write code for these. They are already there, in the File menu or behind everything:

- The data is encrypted, and only opens on the computer and for the person that created it. Pictures and files are inside it.
- A copy of the data is saved and restored with a password. The person can also set a password to open the app.
- The first time, the person is asked to allow the addresses in `connects` and the `api`.
- Light and dark, zoom, a search in lists, a start screen to create and open projects, an editor for the code, and creating a program (`.exe`) to share the app with someone who doesn't have Nyx.

### What Nyx doesn't have

Games and drawing, more than one person using the same data with separate logins, answers that arrive piece by piece, working while the app is closed, printing, other kinds of chart, sending emails without a service, reading files of the computer that the person didn't choose, and running HTML or JavaScript. If a request needs one of these, do the closest thing Nyx can do and tell the person what was left out.

### Check a file

If you can run commands on the computer, this shows the first mistake with its line, or a summary of the app:

```powershell
& "$env:LOCALAPPDATA\Programs\Nyx\nyx.exe" check plants.nyx
```
