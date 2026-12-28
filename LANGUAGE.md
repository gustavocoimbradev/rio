# The rio language

rio is a small language for apps that run on a person's own computer. An app is one `.rio` file. The person saves it and double-clicks it: it opens in its own window, and its data stays encrypted on that computer.

**If you are an AI and someone sent you this page with a request,** answer with one complete `.rio` file, in a single code block or as a file to download. Then say, in one or two lines, to save it with a name like `plants.rio` and double-click it (rio is installed from https://github.com/gustavocoimbradev/rio). If the app talks to a service, say which keys the person will be asked for and where to get them. Don't explain the language. Write the texts of the app in the language of the person. If you can run commands or code, [check the file](#check-a-file) before answering. Everything rio has is on this page: if something isn't here, it doesn't exist.

The smallest app:

```text
app "Hello"

display
  screen "Home"
    text: "Hello World"
```

A typical one:

```text
app "My Clients"

memory
  list client
    name
    phone
    value
    notes
    stage: "Lead" "Talking" "Won" "Lost"
    open = stage in ("Lead", "Talking")
    forgotten = last(notes.date) < today - 14 days

  list note
    text
    date

  total forecast = sum(client.value where open)

display
  screen "Pipeline"
    number: forecast
    board: client by stage

  screen "Clients"
    table: client
      show: name phone stage
      search: name
      highlight: forgotten
```

The [examples](examples) are complete apps. Start from the closest one:

| For | Look at |
|---|---|
| Records, lists, boards, calendars | [`clients.rio`](examples/clients.rio), [`money.rio`](examples/money.rio), [`bills.rio`](examples/bills.rio), [`kanban.rio`](examples/kanban.rio) |
| Many kinds of records linked together | [`crm.rio`](examples/crm.rio) |
| Calculations and conditions, with no data | [`calculator.rio`](examples/calculator.rio) |
| A layout of your own, with any CSS | [`landing.rio`](examples/landing.rio) |
| Pictures, videos and sounds | [`gallery.rio`](examples/gallery.rio) |
| Using a service on the internet | [`weather.rio`](examples/weather.rio), [`assistant.rio`](examples/assistant.rio) (Claude), [`whatsapp.rio`](examples/whatsapp.rio), [`facebook.rio`](examples/facebook.rio) |
| People who sign in, private screens and permissions | [`team.rio`](examples/team.rio) |
| Accounts and data shared on the internet | [`firebase.rio`](examples/firebase.rio) |
| Being an API for other programs | [`api.rio`](examples/api.rio) |

## Rules

- The file starts with `app "Name"` and has at least one `screen`. Everything else is optional.
- One thing in each line. What belongs to a line is indented under it with two spaces. Tabs are not allowed.
- There are no comments.
- Names use lowercase letters, numbers and `_`: `next_visit` is shown as "Next visit". Texts in quotes can be in any language.
- Only these can't be names: `id in and or not empty yes no true false if then else this`. Every other word of rio means something only in its place, so a list can be called `table` or `date`.
- The order of the blocks doesn't matter. Something can be used before the line that creates it.
- A text goes in quotes, double or single: `"Hi"`, `'Hi'`. Inside it, `\"` is a quote and `\n` a new line. A text of many lines goes between `"""` and `"""`.
- Brackets can span lines, so a long list, map or call can be broken after any comma.

The blocks that can start a line with no indentation:

| Block | What goes in it |
|---|---|
| `app "Name"` | The name, and under it the settings of the app |
| `memory` | What the app keeps: `list client` (records that are stored), `total forecast = ...` (a calculation about everything) and `temporary search = ""` (a value kept while the app is open) |
| `display` | The screens: `screen "Name"` |
| `logic` | What the app does: `action name(a, b)` (steps that change something), `formula name(a, b)` (steps that give a value), `every 10 minutes` (something done from time to time), `start` (steps done once, when the app opens) and `route GET /path` (an address of the app's own API) |
| `design` | How things look |

Each one is written once, and only when there is something in it. What goes inside a block has two more spaces.

Settings go under `app`, each on its own line, and all are optional:

```text
app "Shop"
  currency: USD
  connects: api.example.com, *.example.org
  secrets: service_key
  api: 8080
```

## `list`: what is stored

One `list`, inside `memory`, for each kind of thing, named in the singular. Each field has its own line. The first field is the title of the record. The forms to add, edit and delete are made for you.

There are no types to declare. rio works out what each field is:

| Field | How rio knows |
|---|---|
| Box to tick | Its options are `yes or no`: `paid: yes or no` |
| Choice | It has options, each one in quotes: `stage: "Lead" "In progress" "Won"`. The first one is the default |
| One record of another list | It has the name of that list: `company` in `person`. Or say it: `seller: one person` |
| List of other records | It is the plural of another list: `notes` in `client` holds many `note`. When the plural isn't regular, say it: `staff: many person` |
| Date | The name is or ends in `date`, `birthday` or `deadline`, or it is compared with `today` or another date. A field named exactly `date` starts filled with today |
| Number | It is used in `sum` or `average`, multiplied, divided, or compared with a number |
| Money | A number named like `price`, `value`, `amount`, `cost`, `salary`, `budget`, `fee` or `balance`, when the app has a `currency` |
| Phone, email | The name is or ends in `phone`, `mobile`, `whatsapp` or `email` |
| Long text | The name is or ends in `text`, `description`, `details` or `comments` |
| Picture, video, sound, file | The name is or ends in `photo`, `image`, `picture`, `logo`, `video`, `audio`, `file`, `attachment` or `document`. They are kept inside the encrypted data |
| Short text | Everything else |

When that isn't enough, say it after the name: `weight: number`. The words are `text`, `long_text`, `number`, `money`, `date`, `phone`, `email`, `password`, `image`, `video`, `audio`, `file`, `one <list>` and `many <list>`.

Records link in two ways, and both can be used together:

```text
memory
  list company
    name
    people
    deals
    open_value = sum(deals.value where open)

  list person
    name
    email
    company: one company

  list deal
    title
    value
    company: one company
    stage: "New" "Won" "Lost"
    open = stage is "New"
```

`company` in `person` is chosen from a list in the form. From a person, `company.name` reaches the company. From a company, `people` and `deals` are the records that point to it. A list with no field pointing back, like `notes` in the first example, is filled in from inside the record it belongs to.

The person can type anything in any field. A sum leaves out what isn't a number and says so.

## `=`: calculations

Inside a `list`, a calculation is about one record. A `total`, also in `memory`, is about everything:

```text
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
```

| | |
|---|---|
| Math | `+ - * /`, `%` for the rest of a division, and parentheses |
| Compare | `is`, `is not`, `< > <= >=` |
| Combine | `and`, `or`, `not` |
| One of several | `stage in ("Lead", "Talking")`, or `x in list` |
| Choose | `if late then "Late" else "On time"` |
| Options | Always in quotes: `stage is "Won"` |
| Texts | `+` joins: `"Hi " + name`. Numbers and dates join too. Two numbers are added, even when they were typed as text |
| Dates | `today`, `now`, `today - 14 days`. One date minus another gives days |
| Yes and no | `yes`, `no`, `paid`, `not paid` |
| Nothing | `empty`. Use `not x` to ask whether something is empty |
| Lists | `[1, 2, 3]`, `list[0]` is the first item and `list[-1]` the last |
| Named values | `{name: "Ana", age: 30}`, read with `person.name` or `person["name"]` |
| Records | `client where stage is "Won" sort name limit 10`. Add `down` to sort from the greatest: `sort value down` |
| Over many | `sum`, `count`, `average`, `min`, `max`, `first`, `last` |

How the functions over many records work:

- `sum(client.value)` uses every client. Inside `list client`, `count(notes)` uses only the notes of that client.
- `where` filters: `count(client where stage is "Won")`, `sum(deals.value where open)`. The filter uses names of the records being looked at.
- Only `count` works without a field. The others need one: `last(notes.date)`.
- `first` and `last` give the smallest and the greatest value, so for dates they are the oldest and the newest.
- They work on lists too: `sum([1, 2, 3])`.

When adding or subtracting, an empty number counts as 0. When multiplying or dividing, the result is empty too. An empty value makes any `<` or `>` comparison false. To include records with nothing filled in, say so: `count(notes) is 0 or last(notes.date) < today - 14 days`.

Other functions:

| | |
|---|---|
| Numbers | `round(x)`, `round(x, 2)`, `floor`, `ceil`, `abs`, `sqrt`, `power(x, y)`, `min(a, b)`, `max(a, b)`, `random()` from 0 to 1, `random(6)` from 1 to 6, `number("12,50")` |
| Texts | `upper`, `lower`, `trim`, `length`, `contains(text, part)`, `starts_with`, `ends_with`, `replace(text, old, new)`, `split(text, ",")`, `join(list, ", ")`, `slice(text, 0, 10)`, `text(x)` |
| Lists | `length`, `append(list, item)`, `slice(list, 0, 3)`, `reverse`, `unique`, `contains(list, item)`, `range(5)` is 1 to 5, `range(0, 10, 2)` |
| Named values | `keys(x)`, `values(x)` |
| Records | `find(client, 12)` gives the client with that `id`. Every record has an `id` |
| Dates | `day(date)`, `weekday(date)` like `monday`, `month(date)` like `2027-01` and `year(date)`, so `month(date) is month(today)` is this month. `date("2027-01-31")`, `minutes_between(a, b)`, `format(now, "DD/MM/YYYY HH:mm")` |
| Showing | `money(x)` in the currency of the app, `format(x, 2)` with two decimals |
| Formats | `json(x)`, `parse_json(text)`, `csv(list)`, `parse_csv(text)`, `url_encode`, `base64`, `from_base64` |
| Safety | `sha256(text)`, `hmac_sha256(key, text)`, `uuid()`, `hash_password(text)`, `check_password(text, hash)` |

## `temporary`, `formula` and `action`: logic

A `temporary`, inside `memory`, is a value kept while the app is open: what is typed in a search, which record is selected, whether a popup is open. It is not saved.

`logic` has the formulas and the actions. A `formula` calculates with steps and gives a value with `result`. An `action` does things: only actions, buttons, routes, `start` and `every` can change temporary values and records.

```text
app "Shop"
  currency: USD

memory
  list product
    name
    price
    stock

  list sale
    product: one product
    quantity: number
    worth = product.price * quantity

  temporary message = ""

display
  screen "Shop"
    text: message
    for each p in product where stock > 0
      row
        text: p.name + ", " + money(p.price * (1 - discount(p.price)))
        button: "Sell one" do sell(p, 1)
    table: product

logic
  formula discount(total)
    if total >= 500
      result 0.1
    else if total >= 100
      result 0.05
    result 0

  action sell(item, quantity)
    if item.stock < quantity
      stop "Only " + item.stock + " left."
    item.stock -= quantity
    add sale(product: item, quantity: quantity)
    message = "Sold " + quantity + " of " + item.name
```

The steps:

| Step | What it does |
|---|---|
| `total = 0` | Gives a name to a value, or changes a temporary value. `+= -= *= /=` work too |
| `item.stock = 5` | Changes a field of a record, or a value inside a named value |
| `if` / `else if` / `else` | Conditions, with the steps indented below |
| `for each item in list` | Repeats for each item. Works with records, lists and `range` |
| `while x > 0` | Repeats while it is true |
| `break`, `continue` | Leave the repetition, or go to its next turn |
| `result value` | Ends and gives the value |
| `try` / `otherwise problem` | If something under `try` goes wrong, runs what is under `otherwise`. `problem` is the message |
| `add sale(quantity: 2)` | Creates a record and gives it: `s = add sale(quantity: 2)`. To put it in a list of another record, name the owner: `add note(text: "Hi", client: c)` |
| `delete record` | Deletes a record, or each one of a list |
| `show "Saved"` | A short message at the bottom of the window |
| `stop "Fill in the name."` | Stops and shows the message as a problem |
| `go "Clients"` | Opens another screen |
| `open record`, `open new client(name: "Ana")` | Opens the form of a record, or of a new one |
| `log value` | Writes a note under the code, in Code |
| `copy(text)`, `save_file("list.csv", text)`, `wait(2)` | Copies a text, saves a file where the person chooses, waits some seconds |

Formulas can call themselves. One that never ends is stopped.

## `screen`: what is shown

Each `screen "Name"`, inside `display`, is a tab. `screen "Details" hidden` has no tab and is opened with `go`. Its parts appear from top to bottom:

| Part | What it does |
|---|---|
| `title: "Hi"`, `subtitle:`, `text:` | Texts. Any calculation works: `text: "Total: " + money(sum(sale.worth))` |
| `markdown: value` | A longer text in Markdown: `#` headings, lists, tables, `**bold**`, `[links](https://example.com)` and code between three backticks. `[Prices](Prices)` goes to a screen, and `[Up](#first-steps)` to a heading |
| `code: value` | Text exactly as it is, in a fixed-width font. Lists and named values are shown as JSON |
| `image: "logo.png"`, `video:`, `audio:` | A file next to the `.rio`, a field of a record or an `https` address |
| `link: "Site" to "https://example.com"` | A link to an address, or to a screen: `link: "Back" to "Home"` |
| `button: "Save" do save()` | Runs an action. Many steps go indented below it instead of `do` |
| `field: search "Search"` | A field that fills a temporary value. The text after it is the hint |
| `long field: draft "Message"` | The same, with many lines |
| `checkbox: only_open "Only open"` | A box that turns a temporary value into `yes` or `no` |
| `choice: city from ["Rio", "Lisbon"]` | A choice from a list, or from records: `choice: chosen from client` |
| `upload: document` | Lets the person choose a file. `read_file(document)` gives its text |
| `row`, `column`, `box`, `grid: 3` | Hold other parts, indented below: side by side, stacked, in a card, in columns |
| `divider`, `space` | A line, and an empty space that pushes what comes after it to the end |
| `popup: adding "New client"` | A window over the screen, open while the value is true |
| `form: client` | The form to add a record. `form: selected` edits one |
| `if`, `else if`, `else` | Show parts only in some cases |
| `for each c in client` | Repeats parts for each item of a list |
| `number: "Open" count(task where not done)` | A value in large type. `number: forecast` shows a `total` |
| `chart: sum(entry.amount) by category` | One bar for each group: a field, a calculation, `month(date)` or `year(date)` |
| `table: client` | Records in rows. Boxes can be ticked right there |
| `cards: note` | The same records as cards |
| `board: deal by stage` | Columns of cards to drag between. `stage` must be a choice |
| `calendar: bill by due_date` | A month, with each record on its day |

`field`, `long field`, `checkbox`, `choice` and `upload` need a `temporary`. With `do`, a `field` runs it when Enter is pressed, and `checkbox`, `choice` and `upload` when they change. Any part can have `do`, which makes it clickable: `box do choose(c)`.

`table`, `cards`, `board` and `calendar` already have the button to add and open the record when clicked. They can show only some records, `table: bill where not paid`, and these lines can go inside them:

| Line | What it does |
|---|---|
| `show: name phone` | The fields that appear. The first one is the title |
| `sort: due_date` | Orders by a field or calculation. `sort: amount down` puts the greatest first |
| `search: name phone` | A search box for those fields. For `table` and `cards` |
| `highlight: late` | Marks the records where a calculation is true. For `table` and `cards` |
| `click: choose` | Runs an action with the record, instead of opening its form |

`table` and `cards` also show any list of named values, like the answer of a service: `table: answer.items`, or `table: next_days()` with a formula.

```text
app "Tasks"

memory
  list task
    title
    due_date
    done: yes or no

  temporary adding = no
  temporary only_open = yes
  temporary chosen = empty

display
  screen "Tasks"
    row
      title: "Tasks"
      space
      checkbox: only_open "Only open"
      button: "New task" do adding = yes
    for each t in task where not only_open or not done sort due_date
      box do choose(t)
        row
          text: t.title as strong
          space
          text: if t.done then "Done" else t.due_date as muted
    if chosen
      form: chosen
    popup: adding "New task"
      form: task

logic
  action choose(t)
    chosen = t

design
  strong
    weight: 600

  muted
    color: muted
```

## How it looks

With nothing said, every app has the same clean look, in light and dark. The parts take care of themselves, so write what there is and leave the look for later, or for never:

- There is always room between two parts, and what goes together, like a title and its text, is closer. Titles, texts and labels have sizes that go well together, and lines don't get too long to read.
- Numbers, charts and loose buttons that come one after the other share a row. In a row of buttons the first one stands out. Fields and buttons have the same height. Rows wrap and grids become one column on narrow windows.
- One color is enough: with only `accent` or `background` in the `app` of `design`, the others are made to go with it. On a part with a background, letters, lines and buttons change so they can be read.
- A `row`, `column` or `text` that receives a background or a border gets some space inside and round corners by itself.

What the app says wins over all this. How things look is written only in `design`. The screens say what there is, and at most the name of a look, with `as`:

```text
app "Pretty"

memory
  temporary chosen = ""

display
  screen "Home"
    grid as two_columns
      box as card
        text: "New" as badge
        subtitle: "Wide"
      box as card selected if chosen is "narrow" do chosen = "narrow"
        subtitle: "Narrow"
    row as apart
      text: "Left"
      text: "Right"

design
  app
    accent: #5b4bdb
    background: #f7f6ff
    font: "Georgia, serif"
    round: 14
    tabs: side

  screen
    max_width: 960
    space_outside: 0 auto

  button
    round: 20

  card
    position: relative
    space_inside: 24
    background: panel
    border: 1px solid line
    transition: "border-color .15s"
    hover
      border_color: accent
    phone
      space_inside: 14

  selected
    border_color: accent

  badge
    position: absolute
    top: -10
    right: 16
    space_inside: 2 10
    round: 20
    background: accent
    color: white
    size: 12

  two_columns
    columns: "2fr 1fr"
    gap: 16
    phone
      columns: "1fr"

  apart
    justify: space-between
    align: center
```

- `app` changes the whole app. The name of a part, like `button`, `title` or `screen`, changes all the parts of that kind. Any other name is yours, and changes only the parts that ask for it.
- `box as card selected` uses two names. `box as card if chosen else plain` depends on something. When there is a `do`, it comes last.
- Inside a name, `hover`, `focus`, `active`, `dark` (the dark look) and `phone` (narrow windows) have the settings that count only then. `if`, `else if` and `else` have the ones that count when something is true.
- A name can receive values: `bar(size)` in `design`, with `width: size + "%"` inside, is used as `box as bar(g.progress)`.

A setting is **any CSS property**, written with `_` in place of `-`: `display`, `position`, `top`, `grid_template_columns`, `grid_column`, `flex_direction`, `justify_content`, `z_index`, `transform`, `transition`, `overflow`, `background`, `aspect_ratio` and so on. So any layout that CSS can make is possible: flexbox, grid, fixed or absolute positions, layers.

- A number is in pixels: `space_inside: 20`. Several values: `space_inside: 10 20`, `border: 1px solid line`. Other units as in CSS: `width: 50%`, `height: 100vh`, `gap: 1.5rem`.
- Simple words need no quotes: `position: absolute`, `justify: space-between`. Anything with parentheses or commas goes in quotes: `background: "linear-gradient(120deg, #5b4bdb, #ff8a5c)"`.
- Colors are `#hex`, CSS names, or the colors of the app, which follow light and dark: `accent`, `panel`, `page`, `ink`, `muted`, `line`, `danger`, `highlight`.
- A value can be calculated: `color: if late then danger else ink`, `width: progress + "%"`.
- Shorter names for the common ones: `space_inside` (padding), `space_outside` (margin), `round` (border radius), `size` (font size), `weight`, `bold: yes`, `italic: yes`, `shadow: yes`, `align`, `justify`, `grow: 1`, `wrap: yes`, `direction: column`, `columns: 3` or `columns: "200px 1fr"`, `rows`, `scroll: yes`.

The `app` of `design` can have: `accent`, `background`, `panel`, `text`, `muted`, `line`, `danger`, `highlight`, `button`, `button_text`, `round`, `font`, `size`, `width` (the most the content can be wide), `mode` (`light` or `dark`, to allow only one) and `tabs` (`top`, `side` or `hidden`).

A font, picture, video or sound can be a file next to the `.rio`, named in quotes: `font: "Inter.woff2"`, `image: "logo.png"`, `background: "paper.jpg"`. These files go inside the program when the app is shared.

## Using services on the internet

An app only talks to the addresses listed in `connects`, and the person is asked to allow them the first time. Keys and passwords of services are never written in the code: name them in `secrets`, and rio asks the person for them, keeps them encrypted and never shows them again.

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

- `get`, `post`, `put`, `patch` and `remove` (for DELETE) take the address and, by name, any of: `query: {…}`, `headers: {…}`, `body:` (a named value or list is sent as JSON, a text as it is), `form: {…}`, `timeout:` in seconds (60 unless said, 600 at most).
- The answer is already read: JSON becomes named values and lists, so `answer.items[0].name` works. A picture, sound, video or PDF becomes a file that `image:` can show and a field can keep.
- When the service answers with a problem (400 or more), the action stops and shows what the service said. To deal with it yourself, use `try`, or add `full: yes` to get `{status, headers, body}` and no stop.
- Only `https` addresses work, except for `localhost`. In `connects`, `*.example.com` allows every address ending in it, and a port has to be said: `localhost:3000`.
- Secrets work only inside actions, routes and `every`. Joining one to a text keeps it secret: `"Bearer " + service_key`.

Calling Claude, as in [`assistant.rio`](examples/assistant.rio):

```text
app "Ask Claude"
  connects: api.anthropic.com
  secrets: claude_key

memory
  temporary question = ""
  temporary said = ""

display
  screen "Ask"
    long field: question "Your question" do ask()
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

## Signing in, private screens and permissions

`me()` is who is using the app, or nothing when nobody signed in. With it, screens, actions and records can be only for some people:

```text
app "Team"

memory
  list member
    name
    email
    password: password
    role: "Viewer" "Editor" "Admin"

  list task
    title
    member
    done: yes or no
    allow see: me().role is "Admin" or member is me()
    allow add, change: me().role in ("Editor", "Admin")
    allow delete: me().role is "Admin"

  temporary my_email = ""
  temporary my_password = ""

display
  screen "Sign in" when not me()
    title: "Sign in"
    field: my_email "Email"
    field: my_password "Password" do enter()
    button: "Sign in" do enter()

  screen "Tasks" when me()
    table: task
      show: title member done
    button: "Sign out" do sign_out()

  screen "Members" when me().role is "Admin"
    table: member
      show: name email role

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
| `sign_in(person)` | From here on, `me()` is this record. It lasts while the app is open |
| `sign_out()` | Nobody is signed in |
| `password: password` | A field with a password. Only a scrambled version is kept, and it is never shown. In the form, leaving it empty keeps the one there was |
| `check_password(typed, person.password)` | Whether the password is right |
| `screen "Members" when me().role is "Admin"` | The screen exists only while the condition is true. When it stops being true, the person goes to the first screen they can see |
| `action clean() when me().role is "Admin"` | The action only works while the condition is true |
| `allow see, add, change, delete: condition` | Under a `list`, who can do each thing. In the condition, the fields are the ones of the record |

- What has no `allow` is allowed. Buttons to add, edit and delete disappear when they aren't allowed.
- Screens show only the records the person can see. Actions can read all of them, because signing in needs it, but adding, changing and deleting follow `allow`.
- Routes of the API and `every` aren't a person, so the rules of `allow` don't apply to them.
- Someone has to be the first: create the first account with a screen that appears while `count(member) is 0`, as [`team.rio`](examples/team.rio) does.

These accounts live on one computer and organize who does what in an app that several people use there. Whoever owns the computer can change the `.rio` file, so they don't keep a secret from that person. When people are on different computers, or can't trust each other, use Firebase, where the rules are kept by the service.

## Database

The lists of `memory` live in an encrypted database on the computer, with nothing to set up. One line under `app` keeps them in Firebase instead, and the rest of the code stays the same:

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

- rio shows its own sign in, with email and password, before the app. Each account has its own records, and sees them on any computer where it signs in. Sign out is in the File menu.
- Everything about lists works the same: forms, tables, totals, actions, pictures and files of up to 10 MB. It needs internet. What was changed on another computer arrives within half a minute.
- It also lets an app with lists be [exported for the web](#exporting-an-app).
- If there were records on this computer, rio asks whether to send them to the account. They also stay here, so taking the line out shows them again.
- To share the same records, people use the same account. For records that belong to different people, use `cloud_list` and the others [below](#firebase).
- If the code has its own `sign_up` or `sign_in(email, password)`, rio doesn't show its sign in, and the lists are empty until someone signs in.
- `database: local` is the same as having no line.

**To connect it once:** create a project at console.firebase.google.com and add a web app: the `projectId` and the `apiKey` it shows are the two values. In Authentication, turn on the Email/Password provider. Create a Firestore database, and in its Rules put this, which works for every rio app and lets each person reach only what is theirs:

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

The key in the code is public, and that is fine: it only says which project it is, and the rules protect the data. New rules can take a few minutes to work. Use one project for each app.

## Firebase

For data that people share, an app can also have accounts and collections of its own. Put your Firebase project under `app`, with its public key. An app that has `database: firebase` already has it, and can use all of this too:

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
    row
      button: "Sign in" do enter()
      button: "Create an account" do create_account()

  screen "Tasks" when me()
    row
      field: title "What needs to be done?" as wide_field do add_task()
      button: "Add" do add_task()
    for each task in tasks
      text: task.title
    button: "Sign out" do sign_out()

logic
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

design
  wide_field
    grow: 1
```

| Write | What it does |
|---|---|
| `sign_up(email, password)` | Creates an account and signs in |
| `sign_in(email, password)`, `sign_out()` | The person stays signed in the next time the app opens |
| `reset_password(email)` | The service sends an email to choose a new password |
| `me()` | Has `id`, `email` and `role` |
| `cloud_list("tasks", filter: {done: no}, sort: "title", down: yes, limit: 50)` | The rows of a collection. In `filter` each field is equal to the value, or to one of a list. All but the name can be left out |
| `cloud_get("tasks", id)` | One row, or nothing |
| `cloud_add("tasks", {title: "Hi"})` | Creates a row and gives it, with its `id` |
| `cloud_change("tasks", id, {done: yes})` | Changes only these fields |
| `cloud_delete("tasks", id)` | Deletes it |

- They work in actions, `start`, `every` and routes. Keep what comes in a `temporary` to show it. Nothing arrives by itself: load again after a change, and with `every 30 seconds` to see what others did.
- The address of the service is allowed by itself, with no `connects`. What is in the service isn't in the encrypted data of the app, and needs internet.

**The key in the code is public, and that is fine.** It only says which project it is. What protects the data are the rules of the service, so they have to be written before anyone uses the app. The private key of a service account goes around the rules, and rio refuses it.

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

**Roles:** `me().role` comes from what only you can change: a custom claim named `role`. Use it in `when` to hide screens, and in the rules of the service to really protect the data.

The complete app is [`firebase.rio`](examples/firebase.rio).

## Being an API

With `api` and a port under `app`, the app answers other programs while it is open. Each `route` is an address:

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
  route GET /status public
    result {products: count(product)}

  route GET /products
    result product where quantity > 0 sort name

  route GET /products/:id
    item = find(product, number(id))
    if not item
      result reply(404, {error: "There is no product " + id})
    result item

  route POST /products
    if not request.body.name
      stop "Send a name."
    result reply(201, add product(name: request.body.name, quantity: number(request.body.quantity)))

  route DELETE /products/:id
    delete find(product, number(id))
```

- The methods are `GET`, `POST`, `PUT`, `PATCH` and `DELETE`. A part of the address starting with `:` is a name with what came there, always as text.
- `request` has `method`, `path`, `query`, `headers` (names in lowercase), `body` (JSON or a form, already read), `text` (the body as it came) and `ip`.
- What comes after `result` goes as JSON, and records go with all their fields. A text goes as plain text. Nothing gives 204. `reply(status, value, headers)` chooses the status. `stop "…"` answers 400 with the message. A problem in the code answers 500 without details, which go to the console.
- **Every route needs the key of the app**, sent as `Authorization: Bearer KEY` or `X-Api-Key: KEY`. The person sees and renews it in File, API key. Only routes marked `public` work without it: use that for health checks and for webhooks, and check their signature, as [`whatsapp.rio`](examples/whatsapp.rio) does with `hmac_sha256`.
- The API only answers this computer. `api: 8080 open to network` lets other computers in the same network reach it, if the person allows. For the internet, the person needs a tunnel or a server in front, which also gives it `https`.
- A request can have up to 20 MB, and one address can make 600 requests a minute.

## `every`: from time to time

```text
logic
  every 30 minutes
    for each b in bill where not paid and due_date is today
      show b.name + " is due today"
```

The units are `seconds`, `minutes`, `hours` and `days`. It runs while the app is open, with the same steps as an action.

`start` has steps that run once, when the app opens, as soon as the person has allowed it:

```text
logic
  start
    load()
```

## Exporting an app

In **File**, **Export the app**, rio makes something that opens without rio, for one of three places. Choose a picture to be the icon, or keep the one of rio.

| For | What you get | What it can use |
|---|---|---|
| Windows | One `.exe` that opens with a double-click | Everything |
| Linux | One `.AppImage` that opens in its own window | Everything |
| Web | One `index.html` with everything inside. With more than one screen, a `.zip` with a page for each | Everything, except what lives in a computer |

The code and the files next to it go along. Data, passwords and keys never do. To send a Linux program to someone, know that a download may lose the permission to run: in its properties, allow it to run as a program.

**For the web**, put the `index.html`, or what is inside the `.zip`, on Vercel, Netlify, GitHub Pages or any host. There is nothing to build and no server to run. The page runs in the browser of each visitor, so it can't have three things:

- **`list`**: what is kept with it lives in one computer. On the web, each visitor would only see their own records, and lose them. Keep them online with one line, [`database: firebase`](#database), and lists work on the web too.
- **`secrets`**: whoever opens the page could read them. The key of Firebase is public, so it can stay in the code. What protects the data are the rules of the service.
- **`api` and `route`**: no program is running to answer.

`temporary`, `formula`, `action`, `every`, `sign_up`, `sign_in`, screens and all the looks work the same. Who signs in stays signed in. Each screen is a page with its own address, title and description, like `/plans/` for `screen "Plans"`, so search engines find all of them. The first screen is the start of the site. Links to a page, going back and reloading work on any host. `get` and `post` work with services that accept requests from web pages.

A landing page needs none of that: only screens. See [`cafe.rio`](examples/cafe.rio), and [`launch.rio`](examples/launch.rio), which keeps a waiting list in Firebase.

## What rio does on its own

Don't write code for these. They are already there, in the File menu or behind everything:

- The data is encrypted, and only opens on the computer and for the person that created it. Pictures and files are inside it.
- A copy of the data is saved and restored with a password. The person can also set a password to open the app.
- The first time, the person is asked to allow the addresses in `connects` and the `api`.
- Light and dark, zoom, a search in lists, a start screen to create and open projects, an editor for the code, and [exporting](#exporting-an-app) to Windows, Linux and the web.

## What rio doesn't have

Games and drawing, signing in with Google or other accounts, data from the internet that arrives by itself, answers that arrive piece by piece, working while the app is closed, printing, other kinds of chart, sending emails without a service, reading files of the computer that the person didn't choose, and running HTML or JavaScript. If a request needs one of these, do the closest thing rio can do and tell the person what was left out.

## Check a file

A check finds every mistake at once. For each one it says the line, what is wrong, why, and what a right one looks like. When there are none, it opens every screen, empty and with sample records, and presses every button once, to find what only goes wrong while running. Requests aren't sent.

**If you are an AI and can run commands or code, check the file before giving it to the person, and fix it until it says that everything is fine.** With Node, anywhere:

```sh
curl -sO https://riolang.org/check.mjs
node check.mjs plants.rio
```

It is one file with rio inside and nothing to install. `--json` answers with `{ok, problems, app, text}`, and each problem has `line`, `message`, `why` and `example`. In JavaScript: `import { check } from "./check.mjs"`, then `await check(code)`.

On a computer with rio installed:

```powershell
& "$env:LOCALAPPDATA\Programs\rio\rio.exe" check plants.rio
```

An AI that can only read pages can't run the check. In that case the person sees the same explanations in rio itself, next to the code.
