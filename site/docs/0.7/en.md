# Start

##  | Get started | Get started with rio

rio is a small language for personal apps. An app is one `.rio` file: you describe what you keep and what you want to see, and rio makes the window, the forms and the encrypted data.

### 1. Install rio

rio runs on Windows 10 and 11. [Download the installer]({SETUP}), open it and click **Install**. It doesn't ask for administrator rights.

Or open PowerShell, paste this and press Enter:

```
{COMMAND}
```

On Linux, paste this in the terminal. It works on Ubuntu, Fedora, Mint, Debian and others, on Intel and AMD processors:

```
{COMMAND_LINUX}
```

rio isn't digitally signed yet, so Windows may show a warning. Not ready to install? [Try it in the browser](playground).

### 2. Ask an AI for an app

Send this to Claude, ChatGPT, Gemini or another AI. The link teaches it the whole language.

```
{HOME}llms-full.txt

Make a rio app to track my plants: when I watered each one and which are thirsty today.
```

### 3. Open it

In rio, click **New project**, paste the code and click **Save**. Or save it as a file, like `plants.rio`, and double-click it.

### Read your first app

You don't have to write rio to use it, but it was made to be read. This is the smallest app:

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

## rules | Rules of the file | rio syntax: the rules of a .rio file

The syntax of rio in one page: blocks, indentation, names, texts and the settings of an app.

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
| `start` | Steps done once, when the app opens |

Settings go under `app`, each on its own line, and all are optional:

```text
app "Shop"
  currency: USD
  connects: api.example.com, *.example.org
  secrets: service_key
  api: 8080
```

# Data

## data | Data | Data in rio: records, fields and links

How to store records in rio: fields without types, choices, dates, money, pictures and links between records.

One `data` for each kind of thing, named in the singular. List its fields separated by commas, on as many lines as you like. The first field is the title of the record. The forms to add, edit and delete are made for you.

There are no types to declare. rio works out what each field is:

| Field | How rio knows |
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

When that isn't enough, say it on a line of its own: `weight: number`. The words are `text`, `long_text`, `number`, `money`, `date`, `phone`, `email`, `password`, `image`, `video`, `audio`, `file`, `one <data>` and `many <data>`.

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

## calculations | Calculations | Calculations in rio: formulas, totals and functions

Formulas, sums, filters, dates and every function of the rio language, with examples.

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

## screens | Screens | Screens in rio: tables, boards, forms and more

Everything a screen can show in rio: tables, boards, calendars, charts, forms, inputs, layouts and dialogs.

Each `screen "Name"` is a tab. `screen "Details" hidden` has no tab and is opened with `go`. Its parts appear from top to bottom:

| Part | What it does |
|---|---|
| `title: "Hi"`, `subtitle:`, `text:` | Texts. Any calculation works: `text: "Total: " + money(sum(sale.worth))` |
| `code: value` | Text exactly as it is, in a fixed-width font. Lists and named values are shown as JSON |
| `image: "logo.png"`, `video:`, `audio:` | A file next to the `.rio`, a field of a record or an `https` address |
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

## styling | Styling | Styling in rio: themes, styles and any CSS

Change how an app looks: themes, named styles, light and dark, hover, phones and any CSS property.

With nothing said, every app has the same clean look, in light and dark. The parts take care of themselves, so write what there is and leave the look for later, or for never:

- There is always room between two parts, and what goes together, like a title and its text, is closer. Titles, texts and labels have sizes that go well together, and lines don't get too long to read.
- Numbers, charts and loose buttons that come one after the other share a row. In a row of buttons the first one stands out. Fields and buttons have the same height. Rows wrap and grids become one column on narrow windows.
- One color is enough: with only `accent` or `background` in `theme`, the others are made to go with it. On a part with a background, letters, lines and buttons change so they can be read.
- A `row`, `column` or `text` that receives a background or a border gets padding and round corners by itself.

What the app says wins over all this. To change it, any part can end with `as` and the names of styles, `with` and settings, and `do`, in this order:

```text
box as card, selected if chosen == c with padding: 20, hover_border_color: accent do choose(c)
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
  transition: "border-color .15s"
  hover_border_color: accent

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

A font, picture, video or sound can be a file next to the `.rio`, named in quotes: `font: "Inter.woff2"`, `image: "logo.png"`, `background: "paper.jpg"`. These files go inside the program when the app is shared.

# Logic

## logic | Logic | Logic in rio: state, functions and actions

States, functions and actions in rio: conditions, loops, adding and changing records, and handling problems.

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

## services | Online services | Using APIs in rio: requests, keys and Claude

Talk to services on the internet from a rio app: permissions, encrypted keys, requests, and an example with Claude.

An app only talks to the addresses listed in `connects`, and the person is asked to allow them the first time. Keys and passwords of services are never written in the code: name them in `secrets`, and rio asks the person for them, keeps them encrypted and never shows them again.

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

Calling Claude, as in [`assistant.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/assistant.rio):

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

## accounts | Sign in and permissions | Login, private screens and permissions in rio

Make people sign in to a rio app: passwords, roles, private screens, and who can see, add, change or delete each record.

`me()` is who is using the app, or nothing when nobody signed in. With it, screens, actions and records can be only for some people:

```text
app "Team"

data member
  name, email
  password: password
  role: Viewer, Editor, Admin

data task
  title, member
  done: no, yes
  allow see: me().role == Admin or member == me()
  allow add, change: me().role in (Editor, Admin)
  allow delete: me().role == Admin

state my_email = ""
state my_password = ""

action enter()
  person = first(member where email == trim(my_email))
  if not person or not check_password(my_password, person.password)
    stop "The email or the password is wrong."
  my_password = ""
  sign_in(person)

screen "Sign in" when not me()
  title: "Sign in"
  input: my_email, "Email"
  input: my_password, "Password" do enter()
  button: "Sign in" do enter()

screen "Tasks" when me()
  table: task(title, member, done)
  button: "Sign out" do sign_out()

screen "Members" when me().role == Admin
  table: member(name, email, role)
```

| Write | What it does |
|---|---|
| `sign_in(person)` | From here on, `me()` is this record. It lasts while the app is open |
| `sign_out()` | Nobody is signed in |
| `password: password` | A field with a password. Only a scrambled version is kept, and it is never shown. In the form, leaving it empty keeps the one there was |
| `check_password(typed, person.password)` | Whether the password is right |
| `screen "Members" when me().role == Admin` | The screen exists only while the condition is true. When it stops being true, the person goes to the first screen they can see |
| `action clean() when me().role == Admin` | The action only works while the condition is true |
| `allow see, add, change, delete: condition` | Under a `data`, who can do each thing. In the condition, the fields are the ones of the record |

- What has no `allow` is allowed. Buttons to add, edit and delete disappear when they aren't allowed.
- Screens show only the records the person can see. Actions can read all of them, because signing in needs it, but adding, changing and deleting follow `allow`.
- Routes of the API and `every` aren't a person, so the rules of `allow` don't apply to them.
- Someone has to be the first: create the first account with a screen that appears while `count(member) == 0`, as [`team.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/team.rio) does.

These accounts live on one computer and organize who does what in an app that several people use there. Whoever owns the computer can change the `.rio` file, so they don't keep a secret from that person. When people are on different computers, or can't trust each other, use Firebase or Supabase, where the rules are kept by the service.

## cloud | Firebase and Supabase | Connect a rio app to Firebase or Supabase

Accounts and shared data on the internet: where to find the public key, the rules that protect the data, and complete examples.

An app can keep accounts and data on the internet, to share them between people and computers. Put the service under `app`, with its public key:

```text
app "Shared Tasks"
  supabase: "https://your-project.supabase.co", "sb_publishable_your-key"

state email = ""
state password = ""
state title = ""
state tasks = []

action load()
  if me()
    tasks = cloud_list("tasks", filter: {owner: me().id}, sort: "title")

action enter()
  sign_in(email, password)
  password = ""
  load()

action create_account()
  sign_up(email, password)
  password = ""
  load()

action add_task()
  cloud_add("tasks", {title: title, done: no, owner: me().id})
  title = ""
  load()

start
  load()

screen "Sign in" when not me()
  input: email, "Email"
  input: password, "Password" do enter()
  row
    button: "Sign in" do enter()
    button: "Create an account" do create_account()

screen "Tasks" when me()
  row
    input: title, "What needs to be done?" with grow: 1 do add_task()
    button: "Add" do add_task()
  for task in tasks
    text: task.title
  button: "Sign out" do sign_out()
```

With Firebase only the line under `app` changes:

```text
app "Shared Tasks"
  firebase: "your-project-id", "your-web-api-key"

screen "Home"
  text: "The rest of the code is the same."
```

| Write | What it does |
|---|---|
| `sign_up(email, password)` | Creates an account and signs in. If the service asks to confirm the email first, `me()` stays empty |
| `sign_in(email, password)`, `sign_out()` | The person stays signed in the next time the app opens |
| `reset_password(email)` | The service sends an email to choose a new password |
| `me()` | Has `id`, `email` and `role` |
| `cloud_list("tasks", filter: {done: no}, sort: "title", down: yes, limit: 50)` | The rows of a table or collection. In `filter` each field is equal to the value, or to one of a list. All but the name can be left out |
| `cloud_get("tasks", id)` | One row, or nothing |
| `cloud_add("tasks", {title: "Hi"})` | Creates a row and gives it, with its `id` |
| `cloud_change("tasks", id, {done: yes})` | Changes only these fields |
| `cloud_delete("tasks", id)` | Deletes it |

- They work in actions, `start`, `every` and routes. Keep what comes in a `state` to show it. Nothing arrives by itself: load again after a change, and with `every 30 seconds` to see what others did.
- The address of the service is allowed by itself, with no `connects`. What is in the service isn't in the encrypted data of the app, and needs internet.
- An app uses only one of them.

**The key in the code is public, and that is fine.** It only says which project it is. What protects the data are the rules of the service, so they have to be written before anyone uses the app. Secret keys (`sb_secret_…`, `service_role`, or the private key of a service account) go around the rules, and rio refuses them.

**To connect Supabase:** create a project at supabase.com. The address and the publishable key (`sb_publishable_…`) are in the project's API settings. In the SQL Editor, create the table with its rules, so each person only reaches their own rows:

```sql
create table tasks (
  id bigint generated always as identity primary key,
  owner uuid not null default auth.uid(),
  title text not null,
  done boolean not null default false
);

alter table tasks enable row level security;

create policy "own rows" on tasks for all to authenticated
  using ((select auth.uid()) = owner)
  with check ((select auth.uid()) = owner);
```

**To connect Firebase:** create a project at console.firebase.google.com and add a web app: the `projectId` and the `apiKey` it shows are the two values. In Authentication, turn on the Email/Password provider. Create a Firestore database, and in its Rules put:

```text
rules_version = '2';
service cloud.firestore {
  match /databases/{database}/documents {
    match /tasks/{id} {
      allow read, update, delete: if request.auth != null && resource.data.owner == request.auth.uid;
      allow create: if request.auth != null && request.resource.data.owner == request.auth.uid;
    }
  }
}
```

In Firestore a list has to ask only for what the rules allow, so the `filter: {owner: me().id}` is needed.

**Roles:** `me().role` comes from what only you can change: `role` in the `app_metadata` of the user in Supabase, or a custom claim named `role` in Firebase. Use it in `when` to hide screens, and in the rules of the service to really protect the data.

The complete apps are [`supabase.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/supabase.rio) and [`firebase.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/firebase.rio).

## api | API and timers | Make an API with rio, and run things on a timer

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
- **Every route needs the key of the app**, sent as `Authorization: Bearer KEY` or `X-Api-Key: KEY`. The person sees and renews it in File, API key. Only routes marked `public` work without it: use that for health checks and for webhooks, and check their signature, as [`whatsapp.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/whatsapp.rio) does with `hmac_sha256`.
- The API only answers this computer. `api: 8080 open to network` lets other computers in the same network reach it, if the person allows. For the internet, the person needs a tunnel or a server in front, which also gives it `https`.
- A request can have up to 20 MB, and one address can make 600 requests a minute.

### `every`: from time to time

```text
every 30 minutes
  for b in bill where not paid and due_date == today
    show b.name + " is due today"
```

The units are `seconds`, `minutes`, `hours` and `days`. It runs while the app is open, with the same steps as an action.

`start` has steps that run once, when the app opens, as soon as the person has allowed it:

```text
start
  load()
```

# Share

## export | Export: Windows, Linux, web | Export a rio app to Windows, Linux or the web

Turn an app into an .exe, a Linux program or a site for Vercel, Netlify or GitHub Pages, and what an app for the web can use.

In **File**, **Export the app**, rio makes something that opens without rio, for one of three places. Choose a picture to be the icon, or keep the one of rio.

| For | What you get | What it can use |
|---|---|---|
| Windows | One `.exe` that opens with a double-click | Everything |
| Linux | One file that opens in its own window | Everything |
| Web | One `index.html` with everything inside. With more than one screen, a `.zip` with a page for each | Everything, except what lives in a computer |

The code and the files next to it go along. Data, passwords and keys never do. To send a Linux program to someone, know that a download may lose the permission to run: in its properties, allow it to run as a program.

**For the web**, put the `index.html`, or what is inside the `.zip`, on Vercel, Netlify, GitHub Pages or any host. There is nothing to build and no server to run. The page runs in the browser of each visitor, so it can't have three things:

- **`data`**: what is kept with it lives in one computer. On the web, each visitor would only see their own records, and lose them. Keep them online with [Firebase or Supabase](cloud): `cloud_list`, `cloud_add`, `cloud_change` and `cloud_delete`.
- **`secrets`**: whoever opens the page could read them. The key of Firebase and Supabase is public, so it can stay in the code. What protects the data are the rules of the service.
- **`api` and `route`**: no program is running to answer.

`state`, `function`, `action`, `every`, `sign_up`, `sign_in`, screens and all the looks work the same. Who signs in stays signed in. Each screen is a page with its own address, title and description, like `/plans/` for `screen "Plans"`, so search engines find all of them. The first screen is the start of the site. Links to a page, going back and reloading work on any host. `get` and `post` work with services that accept requests from web pages.

A landing page needs none of that: only screens. See [`cafe.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/cafe.rio), and [`launch.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/launch.rio), which keeps a waiting list in Supabase.

## limits | What is ready, and limits | What rio does by itself, and what it doesn't do

Encryption, backups and passwords are already there. This is what rio does on its own, and what it leaves out.

### What rio does on its own

Don't write code for these. They are already there, in the File menu or behind everything:

- The data is encrypted, and only opens on the computer and for the person that created it. Pictures and files are inside it.
- A copy of the data is saved and restored with a password. The person can also set a password to open the app.
- The first time, the person is asked to allow the addresses in `connects` and the `api`.
- Light and dark, zoom, a search in lists, a start screen to create and open projects, an editor for the code, and [exporting](export) to Windows, Linux and the web.

### What rio doesn't have

Games and drawing, signing in with Google or other accounts, data from the internet that arrives by itself, answers that arrive piece by piece, working while the app is closed, printing, other kinds of chart, sending emails without a service, reading files of the computer that the person didn't choose, and running HTML or JavaScript. If a request needs one of these, do the closest thing rio can do and tell the person what was left out.

## check | Check your code | Check a rio file: mistakes explained, for people and AI

One command finds every mistake in a .rio file, says why and how to fix it, and tries every screen and button. It is also how an AI tests its own code.

A check finds every mistake at once. For each one it says the line, what is wrong, why, and what a right one looks like. When there are none, it opens every screen, empty and with sample records, and presses every button once, to find what only goes wrong while running. Requests aren't sent.

**If you are an AI and can run commands or code, check the file before giving it to the person, and fix it until it says that everything is fine.** With Node, anywhere:

```sh
curl -sO https://gustavocoimbradev.github.io/rio/check.mjs
node check.mjs plants.rio
```

It is one file with rio inside and nothing to install. `--json` answers with `{ok, problems, app, text}`, and each problem has `line`, `message`, `why` and `example`. In JavaScript: `import { check } from "./check.mjs"`, then `await check(code)`.

On a computer with rio installed:

```powershell
& "$env:LOCALAPPDATA\Programs\rio\rio.exe" check plants.rio
```

An AI that can only read pages can't run the check. In that case the person sees the same explanations in rio itself, next to the code.
