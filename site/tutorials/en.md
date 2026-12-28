# create-an-app-with-ai | How to create an app with AI without knowing how to code
Ask Claude, ChatGPT or another AI for an app and get a single file that opens with a double-click. From the request to a working app, step by step.

You ask an AI for something simple and get folders, commands and a server to set up. With rio, the answer is **one file**. In this tutorial you make an app to take care of the plants in your home. This is the result:

@demo

## 1. Install rio

[Download rio](download) for Windows or Linux and click **Install**. It is free and asks for no account. If you only want to try it, use the [playground](playground), which runs in the browser.

## 2. Ask the AI

Copy this and paste it into Claude, ChatGPT, Gemini or another AI. The link teaches it the whole language.

```
https://riolang.org/llms-full.txt

Make a rio app to take care of my plants. I want to write down the name,
the place in the house, how many days between waterings and the last one.
Show which ones are thirsty today, with a button to say I watered them.
```

If the AI says it can't open links, open the address, copy the text of the page and paste it with your request.

A good request says three things:

- **What to keep:** name, place, last watering.
- **What to work out:** which ones are thirsty.
- **What to show:** the list for today, with a button.

## 3. Open the app

The answer should look like this one:

```text
app "My Plants"

memory
  list plant
    name
    place
    every_days: number
    last_watering: date
    thirsty = not last_watering or today - last_watering >= every_days

  total thirsty = count(plant where thirsty)

display
  screen "Today"
    number: thirsty
    for each p in plant where thirsty sort name
      row
        text: p.name + ", " + p.place
        space
        button: "Watered" do water(p)
    if thirsty is 0
      text: "Nobody is thirsty today."

  screen "Plants"
    table: plant
      show: name place every_days last_watering
      sort: name

logic
  action water(p)
    p.last_watering = today
    show p.name + " is happy!"
```

In rio, click **New project**, open the **Code** tab, paste the code and click **Save**. The app shows up right away. You can also save the text as `plants.rio` and double-click the file.

## 4. Ask for changes

Send the code back to the AI and say what to change, one thing at a time: "add a photo to each plant" or "show a calendar of the waterings". Replace the code in rio and save. What you already typed stays there.

## 5. If there is a mistake

rio shows the line, the reason and a right example. Click **Copy the message**, paste it into the conversation and ask the AI to fix it. Once is usually enough.

```sample
plant = name | place | every_days | last_watering
plant: Boston fern | Balcony | 2 | @-3
plant: Golden pothos | Living room | 5 | @-5
plant: Succulent | Office | 15 | @-4
plant: Basil | Kitchen | 1 | @-1
plant: Orchid | Bedroom | 7 | @-2
```

# simple-crm | How to make a simple and free client tracker
A CRM of your own, with a sales pipeline to drag, a forecast of what may come in and a mark on who you forgot. It works offline, with no subscription.

A spreadsheet of clients starts well and turns into a mess. A CRM for companies has far too much. In this tutorial you build a **client tracker of your own size**, in one file, with the data on your computer. Try it right here:

@demo

## 1. Start with the clients

`memory` is what the app keeps, and each `list` in it is one kind of thing. Write one field in each line. `display` has the screens. The form to add, edit and delete is made for you.

```text
app "My Clients"
  currency: USD

memory
  list client
    name
    phone
    email
    value
    stage: "Contact" "Proposal" "Won" "Lost"

display
  screen "Clients"
    table: client
      show: name phone value stage
      search: name phone
```

You never said that `value` is money or that `phone` is a phone. rio understands it from the name. And `stage`, with options in quotes, becomes a choice.

## 2. Show the pipeline

One line turns the stages into columns. Dragging a card changes the stage of the client:

```text
display
  screen "Pipeline"
    board: client by stage
      show: name value
```

## 3. Work out what may come in

A client is open until they are won or lost. With that, you can add up only what is still in play:

```text
memory
  list client
    name
    phone
    email
    value
    stage: "Contact" "Proposal" "Won" "Lost"
    open = stage in ("Contact", "Proposal")

  total forecast = sum(client.value where open)
```

## 4. Find out who you forgot

Keep each conversation with its date. If the client is open and the last one was more than 14 days ago, they are marked in the list. The complete app:

```text
app "My Clients"
  currency: USD

memory
  list client
    name
    phone
    email
    value
    stage: "Contact" "Proposal" "Won" "Lost"
    talks
    open = stage in ("Contact", "Proposal")
    forgotten = open and last(talks.date) < today - 14 days

  list talk
    summary
    date

  total forecast = sum(client.value where open)
  total won = sum(client.value where stage is "Won")
  total forgotten = count(client where forgotten)

display
  screen "Pipeline"
    number: forecast
    number: won
    number: forgotten
    board: client by stage
      show: name value

  screen "Clients"
    table: client
      show: name phone value stage
      search: name phone
      sort: name
      highlight: forgotten
```

To write down a conversation, click the client and add it under **Talks**.

## Make it fit your business

Change the stages to yours, like `"Quote" "Approved" "In production" "Delivered"`. Add the fields you miss, like `city` or `birthday`. To open the same list at work and at home, see how to [put the data online](tutorials/put-data-online).

```sample
client = name | phone | email | value | stage
talk = summary | date
client: Sunny Bakery | 555-0110 | hello@bakery.example | 1200 | Proposal
  talk: Sent the proposal | @-3
client: Northside Clinic | 555-0144 | ana@clinic.example | 4800 | Contact
  talk: First meeting | @-20
client: Pine Street Gym | 555-0127 | bruno@gym.example | 2100 | Contact
  talk: Asked for references | @-1
client: Harbor Hotel | 555-0190 | clara@hotel.example | 9500 | Won
  talk: Signed the contract | @-6
client: Lumen Studio | 555-0162 | diego@lumen.example | 1600 | Lost
```

# expense-tracker | How to make an expense tracker app
Write down what comes in and what goes out, see where the money goes in a chart and follow it month by month, without giving anyone access to your bank.

Finance apps tend to show ads, charge every month or ask to connect your bank account. Yours needs none of that. Here you make an **expense tracker that stays on your computer**, encrypted:

@demo

## 1. What to keep

Each line of your statement becomes an `entry`:

```text
memory
  list entry
    description
    amount
    date
    type: "Expense" "Income"
    category: "Food" "Home" "Transport" "Health" "Fun" "Work" "Other"
```

The first option is the one already chosen. Almost everything is an expense, so `Expense` comes first.

## 2. What counts for this month

`month(date)` gives the month of a date. By comparing it with the month of today, the app knows what to show, and turns the month on its own:

```text
    this_month = month(date) is month(today)
```

## 3. Sums and charts

`sum` adds up, `where` filters and `chart` draws. This is the complete app:

```text
app "My Expenses"
  currency: USD

memory
  list entry
    description
    amount
    date
    type: "Expense" "Income"
    category: "Food" "Home" "Transport" "Health" "Fun" "Work" "Other"
    this_month = month(date) is month(today)

  total came_in = sum(entry.amount where type is "Income" and this_month)
  total went_out = sum(entry.amount where type is "Expense" and this_month)
  total left = came_in - went_out

display
  screen "This month"
    number: came_in
    number: went_out
    number: left
    chart: sum(entry.amount where type is "Expense" and this_month) by category
    table: entry where this_month
      show: description amount category date
      sort: date down

  screen "Every month"
    chart: sum(entry.amount where type is "Expense") by month(date)
    table: entry
      show: description amount type category date
      search: description
      sort: date down
```

## 4. Set a limit

Want a warning when you go over? Change the screen to this one:

```text
display
  screen "This month"
    number: went_out
    if went_out > 3000
      text: "You went over $3,000 this month." as warning

design
  warning
    color: danger
    weight: 600
```

## To really use it

- **Write it down right away.** An expense takes a few seconds: description, amount and category.
- **Have few categories.** With seven, the chart tells a story. With thirty, it doesn't.
- **Keep a copy.** In **File**, **Save a copy of the data**, rio makes a file protected by a password.

```sample
entry = description | amount | date | type | category
entry: Salary | 3200 | @0 | Income | Work
entry: Rent | 1100 | @0 | Expense | Home
entry: Groceries | 286.4 | @0 | Expense | Food
entry: Bus pass | 60 | @0 | Expense | Transport
entry: Cinema | 24 | @0 | Expense | Fun
entry: Pharmacy | 31.5 | @0 | Expense | Health
entry: Bakery | 12.8 | @0 | Expense | Food
entry: Salary | 3200 | @-31 | Income | Work
entry: Rent | 1100 | @-31 | Expense | Home
entry: Groceries | 412 | @-33 | Expense | Food
entry: Concert | 85 | @-35 | Expense | Fun
entry: Rent | 1100 | @-62 | Expense | Home
entry: Groceries | 340 | @-64 | Expense | Food
entry: Dentist | 140 | @-66 | Expense | Health
```

# inventory-control | How to make a simple inventory app
Products, minimum quantities, a list of what to buy and buttons for what comes in and goes out. Stock control for a small shop, in one file.

Finding out that something is gone when a customer asks for it is expensive. In this tutorial you make an **inventory app that warns you when to reorder**, with buttons for what comes in and goes out:

@demo

## 1. Add the products

Each product has the quantity there is and the minimum you want to have. Comparing the two tells what is running low:

```text
memory
  list product
    name
    supplier
    cost
    price
    quantity: number
    minimum: number
    low = quantity <= minimum
```

Nobody fills in `low`. It follows the quantity on its own.

## 2. Record what comes in and goes out

`logic` is what the app does. An `action` in it is a set of steps that change something. This one takes from the stock, but first checks that there is enough:

```text
logic
  action take(p)
    if p.quantity < 1
      stop "No more " + p.name + "."
    p.quantity -= 1
```

`stop` interrupts and shows the warning, so the stock never goes below zero.

## 3. Put it together

```text
app "Inventory"
  currency: USD

memory
  list product
    name
    supplier
    cost
    price
    quantity: number
    minimum: number
    low = quantity <= minimum
    worth = quantity * cost

  total products = count(product)
  total to_buy = count(product where low)
  total money_in_stock = sum(product.worth)

display
  screen "Counter"
    number: products
    number: to_buy
    number: money_in_stock
    for each p in product sort name
      row
        text: p.name as strong
        if p.low
          text: "running low" as warning
        space
        text: p.quantity
        button: "Out 1" do take(p)
        button: "In 1" do restock(p)

  screen "To buy"
    table: product where low
      show: name supplier quantity minimum
      sort: supplier

  screen "Products"
    table: product
      show: name quantity minimum cost price supplier
      search: name supplier
      sort: name
      highlight: low

logic
  action restock(p)
    p.quantity += 1

  action take(p)
    if p.quantity < 1
      stop "No more " + p.name + "."
    p.quantity -= 1

design
  strong
    weight: 600

  warning
    color: danger
```

## 4. Send the list to the supplier

A button can copy the shopping list, ready to paste into a message:

```text
display
  screen "To buy"
    button: "Copy the list" do copy_list()
    table: product where low
      show: name supplier quantity minimum

logic
  action copy_list()
    list = "We need:"
    for each p in product where low
      list += "\n- " + p.name
    copy(list)
    show "List copied"
```

## Ideas to go on

Add a picture to each product with the field `photo`, or `expiry: date` to see what expires first. To use it on more than one computer, see how to [put the data online](tutorials/put-data-online).

```sample
product = name | supplier | quantity | minimum | cost | price
product: Coffee beans 1 kg | High Farm | 14 | 6 | 12 | 21
product: White mug | Moon Ceramics | 3 | 8 | 4 | 11
product: Paper filters | Coffee House | 40 | 15 | 1.5 | 3.9
product: Hand grinder | Coffee House | 2 | 2 | 28 | 49
product: French press | Coffee House | 7 | 3 | 18 | 35
```

# appointment-book | How to make an appointment book app
The times of the day, the calendar of the month and how much came in, for a salon, a clinic or anyone who works alone. With buttons to confirm and finish.

A notebook doesn't tell who still has to confirm, and doesn't add up the month. Here you make an **appointment book** with the day on one screen and the month on another:

@demo

## 1. What an appointment is

```text
memory
  list appointment
    client
    phone
    date
    time
    price
    service: "Haircut" "Color" "Nails" "Massage"
    status: "Booked" "Confirmed" "Done" "Missed"
```

`service` and `status` are choices. Change them to yours: `"First visit" "Follow-up"`, `"Bath" "Grooming"` or whatever you offer.

## 2. The day on one screen

The screen of today shows only today, in order of time, with a button that changes with the status:

```text
    for each a in appointment where date is today sort time
      row
        text: a.time + " " + a.client
        space
        if a.status is "Booked"
          button: "Confirm" do a.status = "Confirmed"
        else if a.status is "Confirmed"
          button: "Finish" do a.status = "Done"
```

## 3. The complete appointment book

```text
app "Appointments"
  currency: USD

memory
  list appointment
    client
    phone
    date
    time
    price
    service: "Haircut" "Color" "Nails" "Massage"
    status: "Booked" "Confirmed" "Done" "Missed"
    is_today = date is today

  total today_count = count(appointment where is_today)
  total to_confirm = count(appointment where is_today and status is "Booked")
  total earned_this_month = sum(appointment.price where status is "Done" and month(date) is month(today))

display
  screen "Today"
    number: today_count
    number: to_confirm
    number: earned_this_month
    for each a in appointment where is_today sort time
      row
        text: a.time as strong
        text: a.client + ", " + a.service
        space
        text: a.status as muted
        if a.status is "Booked"
          button: "Confirm" do a.status = "Confirmed"
        else if a.status is "Confirmed"
          button: "Finish" do a.status = "Done"
    button: "New appointment" do open new appointment(date: today)

  screen "Calendar"
    calendar: appointment by date
      show: time client
      sort: time

  screen "All"
    table: appointment
      show: client date time service price status
      search: client phone
      sort: date down

design
  strong
    weight: 700

  muted
    color: muted
```

Always write the time with four digits, like `09:30`, so the order is right.

## 4. Copy the reminder

This button leaves the message ready to paste into the conversation with the client:

```text
logic
  action remind(a)
    copy("Hi, " + a.client + "! Your appointment is today at " + a.time + ". Can I confirm it?")
    show "Message copied"
```

Put `button: "Remind" do remind(a)` next to the button to confirm.

```sample
appointment = client | phone | date | time | price | service | status
appointment: Ana Costa | 555-0110 | @0 | 09:00 | 40 | Haircut | Done
appointment: Bruno Dias | 555-0121 | @0 | 10:30 | 30 | Haircut | Confirmed
appointment: Clara Nunes | 555-0133 | @0 | 14:00 | 95 | Color | Booked
appointment: Diego Alves | 555-0148 | @0 | 16:15 | 60 | Massage | Booked
appointment: Elisa Prado | 555-0151 | @1 | 11:00 | 25 | Nails | Booked
appointment: Hugo Martin | 555-0172 | @3 | 09:30 | 30 | Haircut | Confirmed
appointment: Julia Reyes | 555-0186 | @-2 | 15:00 | 95 | Color | Missed
```

# put-data-online | How to put the data of your app online with Firebase
See the same data at work, at home and in the browser. It is one line of code and a setup you do once, with every click explained.

The data of a rio app stays on your computer. If you want to open it in **more than one place**, one line sends everything to Firebase, the database of Google. The rest of the code doesn't change. This is the app of this tutorial, and it can be yours:

@demo

## 1. Create the project

1. Open [console.firebase.google.com](https://console.firebase.google.com) with your Google account and create a project. Google Analytics isn't needed.
2. On the page of the project, add a **Web** app, with the icon `</>`, and give it any name.
3. You will see a code with many values. Keep only two: the `projectId` and the `apiKey`.

## 2. Turn on accounts

1. In the menu, open **Authentication** and get started.
2. Choose **Email/Password**, turn on the first option and save.

## 3. Create the database

1. In the menu, open **Firestore Database** and create a database. It isn't the Realtime Database, which has a similar name.
2. Choose a place near you. It can't be changed later.
3. Start in **production mode**.

## 4. Paste the rules

The rules decide who sees what. In the **Rules** tab of Firestore, delete what is there, paste this and publish:

@rules

They say that each person reaches only what is theirs. Don't skip this step: the key of the app is public, and the rules are what protects the data.

## 5. Write the line

Put `database` right under the name of the app, with your two values:

```text
app "My Tasks"
  database: firebase "your-project-id", "your-key"

memory
  list task
    title
    due_date
    done: yes or no
    late = not done and due_date < today

  total open = count(task where not done)

display
  screen "Tasks"
    number: open
    table: task
      show: title due_date done
      sort: due_date
      highlight: late
```

Save. The app asks to use the internet and shows a sign in, which comes with rio. Create your account and use it. On another computer, open the same file and sign in with the same email.

If the app already had data, rio asks whether you want to send it. It also stays on the computer.

## If something doesn't work

| What you see | What to do |
|---|---|
| "The rules of the service don't let this person" | Check step 4. New rules can take a few minutes to work: wait and click **Try again** |
| "Turn on accounts with email and password" | Go back to step 2 |
| "The service doesn't know the key" | Copy the `apiKey` again, with no spaces |

## Good to know

- The app now needs internet.
- What changes on one computer shows on the other in about half a minute.
- Each account sees only its own data. For a team to see the same list, use the same account, or see [shared data](docs/firebase).
- Firebase has a free plan with limits for each day. Check the numbers on its website.

```sample
task = title | due_date | done
task: Send the quote | @1 | no
task: Call the printer | @-2 | no
task: Renew the domain | @6 | no
task: Pay the supplier | @0 | yes
task: Book the dentist | @9 | no
```

# publish-a-website | How to make a one-page website and publish it for free
A page for your business, with services, prices and a contact button, made in one file. Then put it online without paying for hosting.

To show what you do, one good page is enough. In this tutorial you make **a website with services and contact** and publish it for free. This is the page, working:

@demo

## 1. Write the page

A website has no `memory`, only screens and how they look. In `display` is what the page says, and in `design` its looks. The words after `as` tie one to the other. This is the whole file. Change the texts and the phone to yours:

```text
app "Lia's Garden"
  language: en
  about: "Gardening for homes and balconies, with a free first visit."

display
  screen "Home" as page
    box as cover
      text: "A garden that fits your home." as headline
      text: "Design, planting and care, from the balcony to the yard." as lead
      row as lower
        link: "Write on WhatsApp" to "https://wa.me/15555550110" as call
    grid as services
      for each s in [{name: "Design", about: "A garden drawn for the light you have.", price: "from $90"}, {name: "Planting", about: "Soil, pots and plants, all in place.", price: "from $150"}, {name: "Monthly care", about: "Pruning, feeding and one visit a month.", price: "$45 a month"}]
        box as roomy
          subtitle: s.name
          text: s.about
          text: s.price as cost
    subtitle: "Questions"
    text: "Do you work in apartments? Yes, small balconies are our favorite."
    text: "Is the visit paid? No, the first one is free."

design
  app
    accent: #2f7d4f
    font: "Georgia, serif"
    round: 14
    tabs: hidden

  cover
    background: "linear-gradient(135deg, #1f5a38, #58a86f)"
    color: white
    space_inside: 64 40
    round: 22
    phone
      space_inside: 36 22

  call
    background: white
    color: #1f5a38
    space_inside: 12 22
    round: 10
    weight: 700
    text_decoration: none

  page
    max_width: 980
    space_outside: 0 auto
    gap: 28

  headline
    size: 42
    weight: 700
    line_height: 1.1
    phone
      size: 30

  lead
    size: 18

  lower
    space_outside_top: 12

  services
    columns: "repeat(auto-fit, minmax(230px, 1fr))"
    gap: 16

  roomy
    space_inside: 22

  cost
    weight: 700
    color: accent
```

`about` is the text that search engines show under the name. In the WhatsApp link, use the country code and the number, digits only.

## 2. See it on a phone

Make the window of rio narrow. What is inside `phone`, like `size: 30` in `headline`, works only on small screens. The grid of services arranges itself.

## 3. Export it for the web

In rio, open **File**, **Export the app** and choose **Web**. In the [playground](playground), the button is **Export for the web**. You get an `index.html`. If the site has more than one screen, it is a `.zip`: extract it before publishing.

## 4. Put it online

The shortest way is Netlify Drop:

1. Put the `index.html` in an empty folder.
2. Open [app.netlify.com/drop](https://app.netlify.com/drop) and drag the folder onto the page.
3. The site gets an address. Create the free account so it stays online and to change its name.

Vercel, GitHub Pages and other hosts work too, because it is a common website, with no server.

## 5. Show up on Google

- In `about`, write what you do and for whom, with the words people use.
- When you have a domain, put `site: "https://yourdomain.com"` under `app` and export again.
- Add the site to [Google Search Console](https://search.google.com/search-console) and ask for it to be indexed.

Want more ideas for the look? See the [examples](examples) of ready pages.

# turn-an-app-into-a-program | How to turn your app into a program to send to someone
Make an .exe for Windows or an .AppImage for Linux that opens with a double-click, with nothing to install. With its own icon and without your data.

Your app turned out well and someone asked for a copy. They don't need to install rio or see any code. In this tutorial you make a **price calculator** and turn it into a program:

@demo

## 1. The app

This calculator stores nothing. A `temporary` is what is on the screen for now, a `formula` works something out, and the result changes as you type:

```text
app "Right Price"
  currency: USD

memory
  temporary material = "20"
  temporary hours = "3"
  temporary hourly_rate = "18"
  temporary profit = "20"

display
  screen "Calculator"
    title: "How much to charge?"
    grid: 2
      column
        text: "Material"
        field: material "20"
      column
        text: "Hours of work"
        field: hours "3"
      column
        text: "Your hourly rate"
        field: hourly_rate "18"
      column
        text: "Profit in %"
        field: profit "20"
    number: "Cost" money(cost())
    number: "Charge" money(price())
    button: "Copy the price" do copy(money(price()))

logic
  formula cost()
    result number(material) + number(hours) * number(hourly_rate)

  formula price()
    result cost() * (1 + number(profit) / 100)
```

## 2. Choose the icon

A square picture, in PNG, looks best. If you don't choose one, the program uses the icon of rio.

## 3. Export

1. Open the app in rio and go to **File**, **Export the app**.
2. Choose **Windows** or **Linux**. You can make one for the other system too.
3. Choose the picture and click **Export**.

The result is a single file, with the name of the app.

## 4. Send it

- **Share a link**, like Google Drive or Dropbox. Many email and chat services block programs.
- **On Windows**, a warning may show up, because the program has no digital signature. The person clicks **More info** and **Run anyway**. Tell them first, so they know it is yours.
- **On Linux**, if it doesn't open, they need to allow it to run in the properties of the file.

## What goes along, and what doesn't

The code and the pictures of the app go. **Your data, your passwords and your keys never do.** Whoever gets it starts with an empty app, and what they add stays on their computer.

When you improve the app, export it and send it again. Their data stays, because rio knows it is the same app.

If they use a phone, export it for the web: see how to [publish a website](tutorials/publish-a-website).
