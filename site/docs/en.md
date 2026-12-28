# Start

##  | Get started | Get started with rio: make your first app with AI

An app is one `.rio` file. An AI writes it, you open it, and it runs in its own window.

### 1. Install rio

**Windows 10 or 11:** [download the installer]({SETUP}) and click **Install**. Or paste this in PowerShell:

```text
{COMMAND}
```

**Linux:** paste this in the terminal:

```text
{COMMAND_LINUX}
```

Windows may show a warning, because rio isn't digitally signed yet. To try it first, use the [playground](playground).

### 2. Ask an AI

Send this to Claude, ChatGPT, Gemini or another AI. The link teaches it the whole language.

```text
{HOME}llms-full.txt

Make a rio app to track my plants: when I watered each one and which are thirsty today.
```

### 3. Open the app

In rio, click **New project**, open the **Code** tab, paste the code and click **Save**. Or save it as `plants.rio` and double-click it.

### Without code

The **Editor** tab makes an app with the mouse. On the left is everything you can add: drag it to the app, or click it. Click a part of the app to change what it says, what it does when clicked and how it looks. **Screens**, **Data** and **Actions** are on the left too. The Editor writes the same `.rio` file, and the **Code** tab shows it.

### A complete app

This one keeps expenses, adds them up, shows a chart and changes the records. Open it in the playground and change it as you like.

```text
app "My Money"
  currency: USD

memory
  list expense
    description
    amount: money
    date: date
    type: "Home" "Food" "Fun"
    paid: yes or no

  total spent = sum(expense.amount)
  total to_pay = sum(expense.amount where not paid)
  temporary search = ""

display
  screen "Home"
    title: "My Money"
    row
      number: "Spent" spent as highlight
      number: "To pay" to_pay
    chart: sum(expense.amount) by type

  screen "Expenses"
    row
      field: search "Search"
      button: "Clear" do clear()
      button: "Pay everything" do pay_all()
    table: expense where contains(description, search)
      show: description amount date type paid
      sort: date down

logic
  action clear()
    search = ""

  action pay_all()
    for each item in expense where not paid
      item.paid = yes
    show "Everything is paid!"

design
  app
    accent: #5b4bdb

  button
    round: 20

  highlight
    space_inside: 24
    background: panel
```

| Block | In this app |
|---|---|
| [`memory`](data) | The expenses, the two [totals](calculations) and what is typed in the search |
| [`display`](screens) | Two screens: one with the numbers and the chart, another with the table |
| [`logic`](logic) | What the two buttons do |
| [`design`](styling) | The main color, round buttons and the look of `highlight` |

The forms to add and edit, the tabs and the encrypted storage come by themselves.

## structure | File structure | rio syntax: the structure of a .rio file

A file is made of blocks. Only `app` and one `screen` are required.

```text
app "Hello"

display
  screen "Home"
    text: "Hello, world!"
```

### Blocks

An app has up to four blocks, and each thing has its place:

| Block | What goes in it |
|---|---|
| `app "Name"` | The name and the settings of the app |
| `memory` | What the app keeps |
| `display` | The screens |
| `logic` | What the app does |
| `design` | How it looks. See [Styling](styling) |

Inside `memory`:

| Write | What it is |
|---|---|
| `list client` | Records that are saved. See [Lists and fields](data) |
| `total sold = ...` | A calculation about everything. See [Calculations](calculations) |
| `temporary search = ""` | A value kept only while the app is open. See [Logic](logic) |

Inside `display`, each `screen "Name"` is a tab. See [Screens](screens).

Inside `logic`:

| Write | What it is |
|---|---|
| `action name(a)` | Steps that change something |
| `formula name(a)` | Steps that give a value |
| `every 10 minutes`, `start` | Steps that run by themselves. See [Timers](timers) |
| `route GET /path` | An address of the app's own API. See [API](api) |

### Writing

- Indent with two spaces. There are no tabs and no comments.
- The order of the blocks doesn't matter.
- One thing in each line. What belongs to a line goes below it, with two more spaces.
- Names use lowercase letters, numbers and `_`. `next_visit` is shown as "Next visit".
- Texts go in quotes, double or single: `"Hi"`, `'Hi'`. Use `\n` for a new line, and `"""` around a text of many lines.
- Inside brackets, a long line can break after a comma.
- These can't be names: `id in and or not empty yes no true false if then else this`.

### App settings

| Setting | What it does |
|---|---|
| `currency: USD` | Shows money in this currency |
| `connects: api.example.com` | Addresses the app can talk to. See [Online services](services) |
| `secrets: service_key` | Keys that rio asks the person for |
| `database: firebase` | Keeps the records of `list` in Firebase. See [Database](database) |
| `firebase:` | Accounts and data on the internet. See [Firebase](firebase) |
| `api: 8080` | Turns on the app's own [API](api) |

# Data

## data | Lists and fields | Lists in rio: records and fields

A `list` keeps records of one kind. Write one field in each line, and rio makes the forms to add, edit and delete.

```text
app "Bills"
  currency: USD

memory
  list bill
    name
    amount
    due_date
    category: "Home" "Food" "Fun"
    paid: yes or no
    receipt_photo
    comments

display
  screen "Bills"
    table: bill
```

Name it in the singular. The first field is the title of the record.

### Types

There is nothing to declare. rio finds the type by the name and by the use:

| Type | How rio knows |
|---|---|
| Short text | Any other field |
| Long text | Ends in `text`, `description`, `details` or `comments` |
| Number | Is added up, multiplied, divided or compared with a number |
| Money | A number called `price`, `value`, `amount`, `cost`, `salary`, `budget`, `fee` or `balance`, with a `currency` in the app |
| Date | Ends in `date`, `birthday` or `deadline`, or is compared with a date. `date` alone starts with today |
| Choice | Has options, in quotes: `stage: "Lead" "Won"`. The first is the default |
| Box to tick | Its options are `yes or no` |
| Phone, email | Ends in `phone`, `mobile`, `whatsapp` or `email` |
| Picture, video, sound, file | Ends in `photo`, `image`, `picture`, `logo`, `video`, `audio`, `file`, `attachment` or `document` |
| Another record | Has the name of another list. See [Links](links) |

### Choose the type yourself

Write it after the name: `weight: number`.

The types are `text`, `long_text`, `number`, `money`, `date`, `phone`, `email`, `password`, `image`, `video`, `audio` and `file`.

## links | Links between records | Links between records in rio

A field with the name of another list points to one of its records. In the plural, it is a list of them.

```text
app "Sales"

memory
  list company
    name
    people

  list person
    name
    email
    company

display
  screen "Companies"
    table: company

  screen "People"
    table: person
      show: name company
```

| Write | What it is |
|---|---|
| `company` | One company, chosen from a list in the form |
| `people` | All the people that point to this company |
| `seller: one person` | One person, in a field with another name |
| `staff: many person` | Many people, in a field with another name |

### Read a link

- From a person, `company.name` is the name of the company.
- From a company, `count(people)` is how many people it has.

A list also works alone, with no field pointing back. It is then filled in inside its own record.

## calculations | Calculations | Calculations in rio: formulas, totals and filters

Use `=` inside a list for each record, and `total` for all of them.

```text
app "Stock"
  currency: USD

memory
  list product
    name
    price
    quantity
    minimum
    worth = price * quantity
    low = quantity <= minimum

  total stock_value = sum(product.worth)
  total to_buy = count(product where low)

display
  screen "Stock"
    number: stock_value
    number: to_buy
    table: product
      highlight: low
```

### Operators

| For | Write |
|---|---|
| Math | `+ - * / %` and parentheses |
| Compare | `is`, `is not`, `< > <= >=` |
| Combine | `and`, `or`, `not` |
| One of several | `stage in ("Lead", "Won")` |
| Choose | `if late then "Late" else "On time"` |
| Join texts | `"Hi " + name` |
| Dates | `today`, `now`, `today - 14 days`. A date minus a date gives days |
| Nothing | `empty`. `not phone` asks if it is empty |

Options always go in quotes: `stage is "In progress"`.

### Add up many records

| Write | What it gives |
|---|---|
| `count(client)` | How many |
| `sum(client.value)` | The sum of a field |
| `average`, `min`, `max` | The average, the smallest and the greatest |
| `first(note.date)`, `last(note.date)` | The oldest and the newest |

Inside `list client`, `count(notes)` counts only the notes of that client.

### Filter and sort

| Write | What it does |
|---|---|
| `client where stage is "Won"` | Only some records |
| `client sort name` | In order. `sort value down` starts from the greatest |
| `client limit 10` | Only the first ones |

They go together: `client where open sort value down limit 5`.

### Empty values

- In a sum they count as 0. In a multiplication the result is empty.
- A comparison with `<` or `>` is false.

## functions | Functions | Every function of rio

Every function of rio, ready to use in any calculation or action.

### Numbers

| Function | What it gives |
|---|---|
| `round(x)`, `round(x, 2)` | Rounded |
| `floor(x)`, `ceil(x)` | Rounded down, or up |
| `abs(x)`, `sqrt(x)`, `power(x, y)` | Without the sign, square root, power |
| `min(a, b)`, `max(a, b)` | The smallest, or the greatest |
| `random()`, `random(6)` | From 0 to 1, or from 1 to 6 |
| `number("12,50")` | A text as a number |
| `money(x)`, `format(x, 2)` | A text with the currency, or with 2 decimals |

### Texts

| Function | What it gives |
|---|---|
| `upper(x)`, `lower(x)`, `trim(x)` | In capitals, in small letters, without spaces around |
| `length(x)` | How many letters |
| `contains(x, "a")`, `starts_with`, `ends_with` | `yes` or `no` |
| `replace(x, "a", "b")` | With `a` changed to `b` |
| `slice(x, 0, 10)` | The first 10 letters |
| `split(x, ",")`, `join(list, ", ")` | A text into a list, and back |
| `text(x)` | Anything as a text |

### Dates

| Function | What it gives |
|---|---|
| `day(x)`, `month(x)`, `year(x)` | `month` is like `2027-01`, so `month(date) is month(today)` is this month |
| `weekday(x)` | Like `monday` |
| `minutes_between(a, b)` | The minutes from one to the other |
| `format(now, "DD/MM/YYYY HH:mm")` | Written your way |
| `date("2027-01-31")` | A text as a date |

### Lists and named values

| Write | What it gives |
|---|---|
| `[1, 2, 3]` | A list. `list[0]` is the first and `list[-1]` the last |
| `{name: "Ana", age: 30}` | Named values, read with `x.name` |
| `length(x)`, `reverse(x)`, `unique(x)` | How many, backwards, without repeating |
| `append(list, x)`, `slice(list, 0, 3)` | With one more item, or a piece |
| `range(5)`, `range(0, 10, 2)` | From 1 to 5, or from 0 to 10 by 2 |
| `keys(x)`, `values(x)` | The names, and the values |
| `find(client, 12)` | The record with this `id` |

### Formats and safety

| Function | What it does |
|---|---|
| `json(x)`, `parse_json(x)` | Writes and reads JSON |
| `csv(list)`, `parse_csv(x)` | Writes and reads CSV |
| `url_encode(x)`, `base64(x)`, `from_base64(x)` | Codes for addresses and services |
| `hash_password(x)`, `check_password(x, hash)` | Keeps and checks a password |
| `sha256(x)`, `hmac_sha256(key, x)`, `uuid()` | Signatures, and a unique code |

# Screens

## screens | Screens and parts | Screens in rio: texts, layout and conditions

Each `screen`, inside `display`, is a tab of the app. What you write in it appears from top to bottom.

```text
app "Notes"

memory
  list note
    title
    text

display
  screen "Home"
    title: "Welcome"
    text: "You have " + count(note) + " notes."
    row
      button: "See them" do go "Notes"
      button: "New note" do open new note

  screen "Notes"
    cards: note
```

`screen "Details" hidden` has no tab. Open it with `go "Details"`.

### Show

| Part | What it shows |
|---|---|
| `title:`, `subtitle:`, `text:` | A text or a calculation |
| `number: "Open" count(task)` | A value in large type |
| `image: "logo.png"`, `video:`, `audio:` | A file next to the `.rio`, a field or an `https` address |
| `markdown: value` | A longer text with headings, lists, tables, **bold** and links |
| `code: value` | A text exactly as it is |
| `link: "Site" to "https://..."` | A link to an address or to a screen |
| `button: "Save" do save()` | Runs an [action](logic) |

For records, see [Lists and charts](lists). To type and choose, see [Forms and fields](inputs).

### Organize

| Part | What it does |
|---|---|
| `row`, `column` | Side by side, or stacked |
| `box` | A card |
| `grid: 3` | Columns |
| `divider`, `space` | A line, or an empty space that pushes the rest to the end |

What goes inside is indented below.

### Repeat and hide

| Part | What it does |
|---|---|
| `for each c in client` | Repeats for each record |
| `if`, `else if`, `else` | Shows only in some cases |

Any part can be clicked: `box do choose(c)`.

## lists | Lists and charts | Tables, boards, calendars and charts in rio

Each one has the button to add, and opens the record with a click.

```text
app "Bills"
  currency: USD

memory
  list bill
    name
    amount
    due_date
    status: "Open" "Paid"
    late = status is "Open" and due_date < today

display
  screen "List"
    table: bill where status is "Open"
      show: name amount due_date
      sort: due_date
      search: name
      highlight: late

  screen "Month"
    calendar: bill by due_date
      show: name amount
    chart: sum(bill.amount) by status
```

### Kinds

| Part | What it shows |
|---|---|
| `table: client` | Rows |
| `cards: note` | Cards |
| `board: deal by stage` | Columns to drag between, one for each option |
| `calendar: bill by due_date` | A month |
| `chart: sum(bill.amount) by category` | One bar for each group. It can be `by month(date)` |

`where` filters: `table: bill where not paid`.

### Lines that go inside

| Line | What it does |
|---|---|
| `show: name phone` | The fields that appear. The first is the title |
| `sort: due_date` | Orders. `sort: amount down` starts from the greatest |
| `search: name phone` | A search box. For `table` and `cards` |
| `highlight: late` | Marks some records. For `table` and `cards` |
| `click: choose` | Runs an action instead of opening the record |

`table` and `cards` also show the answer of a service: `table: answer.items`.

## inputs | Forms and fields | Forms, fields and popups in rio

`form` adds or edits a record. The other fields fill a [`temporary`](logic) value.

```text
app "Tasks"

memory
  list task
    title
    due_date
    done: yes or no

  temporary adding = no
  temporary only_open = yes

display
  screen "Tasks"
    row
      checkbox: only_open "Only open"
      space
      button: "New task" do adding = yes
    table: task where not only_open or not done
    popup: adding "New task"
      form: task
```

| Part | What it does |
|---|---|
| `form: client` | Adds a record. `form: chosen` edits one |
| `field: search "Search"` | One line. The text is the hint |
| `long field: draft "Message"` | Many lines |
| `checkbox: only_open "Only open"` | `yes` or `no` |
| `choice: city from ["Rio", "Lisbon"]` | One of a list. Or of the records: `from client` |
| `upload: document` | A file. `read_file(document)` gives its text |
| `popup: adding "New"` | A window over the screen, open while the value is `yes` |

### Do something when it changes

Add `do`: `field: question do ask()` runs on Enter. The others run when they change.

## styling | Styling | Styling in rio: design and any CSS

Every app already looks good, in light and dark. To change something, write it in `design`. The screens only say what there is.

```text
app "Pretty"

display
  screen "Home"
    grid as two_columns
      box as card
        subtitle: "Wide"
      box as card
        subtitle: "Narrow"
    text: "In red" as warning

design
  button
    round: 20

  card
    space_inside: 24
    background: panel
    round: 14
    hover
      border_color: accent

  two_columns
    columns: "2fr 1fr"
    phone
      columns: "1fr"

  warning
    color: red
    weight: 600
```

| In `design` | What it changes |
|---|---|
| `app` | The colors and the letters of the whole app. See [Themes](themes) |
| The name of a part, like `button` or `title` | All the parts of this kind |
| A name of yours, like `card` | Only the parts that ask for it, with `as` |

| On the screen | What it does |
|---|---|
| `box as card` | Looks like `card` |
| `box as card big` | Uses two of them |
| `box as card if chosen` | Only in some cases. It can have an `else`: `as card if chosen else plain` |

When there is a `do`, it comes last: `box as card do choose(c)`.

### Settings

**Any CSS property works**, with `_` in place of `-`: `z_index`, `grid_column`, `aspect_ratio`.

| Short name | What it is |
|---|---|
| `size`, `weight`, `bold`, `italic` | The letters |
| `align`, `justify`, `direction`, `wrap`, `grow` | The position |
| `columns`, `rows`, `gap` | The grid |
| `space_inside`, `space_outside` | The space around what is in the part, and around the part |
| `round`, `shadow`, `scroll` | Round corners, shadow, scrolling |

### Values

- Numbers are pixels: `space_inside: 10 20`. Other units work too: `width: 50%`.
- With parentheses or commas, use quotes: `"linear-gradient(120deg, #5b4bdb, #ff8a5c)"`.
- Values can be calculated: `color: if late then danger else ink`.
- These colors follow light and dark: `accent`, `panel`, `page`, `ink`, `muted`, `line`, `danger`, `highlight`.

### Only sometimes

Inside a name, these have the settings that count only sometimes:

| Write | When |
|---|---|
| `hover`, `focus`, `active` | With the mouse over, chosen, pressed |
| `dark` | In the dark look |
| `phone` | In narrow windows |
| `if`, `else` | When something is true |

### With values

A name can receive values, to look different in each place:

```text
display
  screen "Goals"
    for each g in goal
      box as bar(g.progress)

design
  bar(size)
    width: size + "%"
    height: 8
    background: accent
```

## themes | Themes | Themes in rio: colors, fonts and tabs of an app

The `app` inside `design` changes the whole app. One color is enough: rio makes the others go with it.

```text
app "Pretty"

display
  screen "Home"
    title: "Hello"
    button: "Save" do show "Saved"

design
  app
    accent: #5b4bdb
    font: "Georgia, serif"
    round: 14
    tabs: side
```

| Setting | What it changes |
|---|---|
| `accent`, `background`, `panel` | The main colors |
| `text`, `muted`, `line` | Letters, soft letters and lines |
| `danger`, `highlight` | Problems and marked records |
| `button`, `button_text` | The main button |
| `font`, `size` | The letters |
| `round` | Round corners |
| `width` | The most the content can be wide |
| `mode` | `light` or `dark`, to allow only one |
| `tabs` | `top`, `side` or `hidden` |

A font can be a file next to the `.rio`: `font: "Inter.woff2"`.

# Logic

## logic | Actions and formulas | Logic in rio: actions, formulas and temporary values

A `temporary` remembers, a `formula` calculates and an `action` changes things.

```text
app "Shop"
  currency: USD

memory
  list product
    name
    price
    stock: number

  temporary message = ""

display
  screen "Shop"
    text: message
    for each p in product
      row
        text: p.name + ", " + money(discount(p.price))
        button: "Sell" do sell(p)
    table: product

logic
  formula discount(price)
    if price >= 100
      result price * 0.9
    result price

  action sell(item)
    if item.stock is 0
      stop "There is none left."
    item.stock -= 1
    message = "Sold " + item.name
```

A `temporary` isn't saved: it starts again when the app opens.

### Change

| Step | What it does |
|---|---|
| `message = "Hi"` | Changes a temporary value, or gives a name to a new one. `+= -= *= /=` work too |
| `item.stock = 5` | Changes a field of a record |
| `add sale(quantity: 2)` | Creates a record |
| `delete item` | Deletes a record, or all of a list |

### Decide and repeat

| Step | What it does |
|---|---|
| `if`, `else if`, `else` | Only in some cases |
| `for each item in list` | For each item |
| `while x > 0` | While it is true |
| `break`, `continue` | Leaves the repetition, or goes to the next turn |
| `result value` | Ends, and gives the value |

### Tell the person

| Step | What it does |
|---|---|
| `show "Saved"` | A short message |
| `stop "Fill in the name."` | Stops, with a problem |
| `go "Clients"` | Opens a screen |
| `open client`, `open new client(name: "Ana")` | Opens the form of a record, or of a new one |
| `copy(text)` | Copies a text |
| `save_file("list.csv", text)` | Saves a file |

### When something goes wrong

| Step | What it does |
|---|---|
| `try` and `otherwise problem` | Runs other steps if the first ones fail. `problem` is the message |
| `log value` | Writes a note under the code |
| `wait(2)` | Waits 2 seconds |

## timers | Timers | Timers in rio: run steps by themselves

`every` runs from time to time, and `start` once, when the app opens.

```text
app "Reminders"

memory
  list bill
    name
    due_date
    paid: yes or no

display
  screen "Bills"
    table: bill

logic
  start
    show "You have " + count(bill where not paid) + " bills to pay."

  every 30 minutes
    for each b in bill where not paid and due_date is today
      show b.name + " is due today"
```

The units are `seconds`, `minutes`, `hours` and `days`. They only run while the app is open.

# People and internet

## accounts | Sign in and permissions | Login, private screens and permissions in rio

For an app that several people use on the same computer. `me()` is who signed in.

```text
app "Team"

memory
  list member
    name
    email
    password: password
    role: "Editor" "Admin"

  list task
    title
    member
    allow see: me().role is "Admin" or member is me()
    allow delete: me().role is "Admin"

  temporary my_email = ""
  temporary my_password = ""

display
  screen "Sign in" when not me()
    field: my_email "Email"
    field: my_password "Password" do enter()
    button: "Sign in" do enter()

  screen "Tasks" when me()
    table: task
    button: "Sign out" do sign_out()

  screen "Members" when me().role is "Admin" or count(member) is 0
    table: member

logic
  action enter()
    person = first(member where email is trim(my_email))
    if not person or not check_password(my_password, person.password)
      stop "The email or the password is wrong."
    my_password = ""
    sign_in(person)
```

| Write | What it does |
|---|---|
| `sign_in(person)`, `sign_out()` | Changes who `me()` is |
| `password: password` | A password, kept scrambled and never shown |
| `check_password(typed, person.password)` | If it is right |
| `screen "Members" when ...` | The screen exists only for some people |
| `action clean() when ...` | The action works only for some people |
| `allow see, add, change, delete: ...` | Who can do each thing with the records |

What has no `allow` is allowed to everyone.

**This isn't a lock against the owner of the computer,** who can change the `.rio` file. For people on different computers, use [Firebase](firebase).

A complete example: [`team.rio`](examples/team.rio).

## database | Database | The database of a rio app: local or Firebase

Records live in an encrypted database on the computer. One line under `app` keeps them in Firebase, and the rest of the code stays the same.

```text
app "My Clients"
  database: firebase "your-project-id", "your-web-api-key"

memory
  list client
    name
    phone
    value

display
  screen "Clients"
    table: client
      show: name phone value
```

### What changes

- rio shows its own sign in, with email and password.
- Each account sees its own records, on any computer.
- The app needs internet, and can be [exported for the web](export).
- rio asks before sending the records that were on this computer. They also stay there.

To share the same records, use the same account. For records of different people, use [`cloud_list`](firebase).

### Set it up once

1. Create a project at console.firebase.google.com and add a web app.
2. Copy its `projectId` and `apiKey` into the line. The key is public.
3. In Authentication, turn on Email/Password.
4. Create a Firestore database, and put this in its Rules:

```text
rules_version = '2';
service cloud.firestore {
  match /databases/{database}/documents {
    match /people/{person}/{document=**} {
      allow read, write: if request.auth != null && request.auth.uid == person;
    }
  }
}
```

These rules let each person reach only what is theirs. New rules can take a few minutes to work. Use one project for each app. Files can have up to 10 MB.

## firebase | Firebase | Connect a rio app to Firebase

Accounts and data on the internet, shared between people and computers.

```text
app "Shared Tasks"
  firebase: "your-project-id", "your-web-api-key"

memory
  temporary email = ""
  temporary password = ""
  temporary title = ""
  temporary tasks = []

display
  screen "Sign in" when not me()
    field: email "Email"
    field: password "Password" do enter()
    button: "Sign in" do enter()

  screen "Tasks" when me()
    field: title "What needs to be done?" do add_task()
    for each task in tasks
      text: task.title

logic
  action load()
    if me()
      tasks = cloud_list("tasks", filter: {owner: me().id}, sort: "title")

  action enter()
    sign_in(email, password)
    password = ""
    load()

  action add_task()
    cloud_add("tasks", {title: title, owner: me().id})
    title = ""
    load()

  start
    load()
```

### Accounts

| Write | What it does |
|---|---|
| `sign_up(email, password)` | Creates an account and signs in |
| `sign_in(email, password)`, `sign_out()` | The person stays signed in the next time |
| `reset_password(email)` | Sends an email to choose a new one |
| `me()` | Has `id`, `email` and `role` |

### Data

| Write | What it does |
|---|---|
| `cloud_list("tasks", filter: {done: no}, sort: "title", limit: 50)` | The rows. Only the name is required |
| `cloud_get("tasks", id)` | One row |
| `cloud_add("tasks", {title: "Hi"})` | Creates |
| `cloud_change("tasks", id, {done: yes})` | Changes |
| `cloud_delete("tasks", id)` | Deletes |

Nothing arrives by itself. Load again after a change, or with [`every`](timers).

### Set up Firebase

1. Create a project at console.firebase.google.com and add a web app.
2. Copy its `projectId` and `apiKey`.
3. In Authentication, turn on Email/Password.
4. Create a Firestore database, and put this in its Rules:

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

In Firebase, the `filter: {owner: me().id}` is required.

### Is the key safe in the code?

Yes, this key is public. **The rules of the service protect the data,** so write them before anyone uses the app. rio refuses secret keys.

### Roles

`me().role` comes from a custom claim in Firebase. Use it in the rules too, not only in `when`.

Complete example: [`firebase.rio`](examples/firebase.rio).

## services | Online services | Using APIs in rio: requests, keys and Claude

Get and send information on the internet. List the addresses in `connects`, and the person allows them the first time.

```text
app "Rates"
  connects: api.frankfurter.app

memory
  temporary rates = empty

display
  screen "Rates"
    button: "Load" do load()
    if rates
      for each name in keys(rates)
        text: name + ": " + rates[name]

logic
  action load()
    answer = get("https://api.frankfurter.app/latest", query: {from: "USD"})
    rates = answer.rates
```

### Requests

| Write | What it does |
|---|---|
| `get(address)` | Reads |
| `post`, `put`, `patch`, `remove` | Send, change and delete |

| Option | What it is |
|---|---|
| `query: {…}` | What goes after the `?` in the address |
| `headers: {…}` | Headers |
| `body: {…}` | What is sent, as JSON |
| `form: {…}` | What is sent, as a form |
| `timeout: 120` | How many seconds to wait. Without it, 60 |
| `full: yes` | Gives `{status, headers, body}`, and doesn't stop on a problem |

JSON is already read: `answer.items[0].name`. If the service refuses, the action stops and shows why.

### Keys

Never write a key in the code. Name it in `secrets`: rio asks the person for it and keeps it encrypted.

```text
app "Ask Claude"
  connects: api.anthropic.com
  secrets: claude_key

memory
  temporary question = ""
  temporary said = ""

display
  screen "Ask"
    long field: question "Your question"
    button: "Ask" do ask()
    text: said as reply

logic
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
    for each block in answer.content
      if block.type is "text"
        said += block.text

design
  reply
    white_space: pre-wrap
```

### Addresses

- Only `https` works, except for `localhost`.
- `*.example.com` allows every address that ends like this.
- A port has to be written: `localhost:3000`.

## api | Your own API | Make an API with rio: routes, keys and webhooks

Other programs can read and change the data of the app while it is open.

```text
app "Stock API"
  api: 8080

memory
  list product
    name
    quantity

display
  screen "Stock"
    table: product

logic
  route GET /products
    result product where quantity > 0 sort name

  route GET /products/:id
    item = find(product, number(id))
    if not item
      result reply(404, {error: "Not found"})
    result item

  route POST /products
    result reply(201, add product(name: request.body.name, quantity: number(request.body.quantity)))
```

### Routes

| Write | What it is |
|---|---|
| `route GET /products` | Also `POST`, `PUT`, `PATCH` and `DELETE` |
| `/products/:id` | `id` is what came in this place, as a text |
| `request.body`, `request.query`, `request.headers` | What was sent. Also `method`, `path`, `text` and `ip` |
| `result value` | Answers with JSON |
| `reply(404, value)` | Answers with another status |
| `stop "Send a name."` | Answers 400 with the message |

### Who can use it

- Each request needs the key of the app: `Authorization: Bearer KEY`. It is in **File**, **API key**.
- `route GET /status public` works without the key. For webhooks, check the signature, as in [`whatsapp.rio`](examples/whatsapp.rio).
- Only this computer reaches it. `api: 8080 open to network` opens it to the local network.
- The limits are 20 MB for each request, and 600 requests a minute.

# Share

## export | Export an app | Export a rio app to Windows, Linux or the web

In rio, go to **File**, **Export the app**, and choose an icon. Who receives it doesn't need rio.

| For | What you get |
|---|---|
| Windows | One `.exe` |
| Linux | One `.AppImage`. If it doesn't open, allow it to run in its properties |
| Web | One `index.html`, or a `.zip` with a page for each screen |

Your data, passwords and keys never go along.

### Put it on the web

Send the files to Vercel, Netlify, GitHub Pages or any other host. There is no server to run.

Each screen has its own address, like `/plans/`, and search engines find all of them.

### What doesn't work on the web

| Not on the web | Why, and what to use |
|---|---|
| `list` | It lives in one computer. Add [`database: firebase`](database) |
| `secrets` | Anyone could read them in the page |
| `api`, `route` | No program is running to answer |

Examples: [`cafe.rio`](examples/cafe.rio), and [`launch.rio`](examples/launch.rio) with a waiting list.
