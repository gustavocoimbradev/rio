"""What the site says about each example and each component, with the sample records they open with.

Samples: "kind = fields" gives the order of the values, and "kind: values" is one record. A record
indented under another belongs to it. @-3 is a date three days ago.
"""

# (file, group, title, description, sample)
EXAMPLES = [
("crm", "Business", "Sales CRM", "Companies, people and deals in one place: a pipeline to drag deals through, forecasts by chance of winning, and a list of what went quiet.", """
company = name | website | phone | size
person = name | role | email | phone | company
deal = title | company | value | stage | close_date | owner
activity = text | date | kind
company: Blue Oven Bakery | blueoven.example | 555-0110 | Small
company: Northside Clinic | northside.example | 555-0144 | Medium
company: Harbor Hotels | harbor.example | 555-0190 | Large
company: Pine Street Gym | pinestreet.example | 555-0127 | Small
person: Ana Costa | Owner | ana@blueoven.example | 555-0111 | 1
person: Marcus Lee | Manager | marcus@northside.example | 555-0145 | 2
person: Julia Reyes | Purchasing | julia@harbor.example | 555-0191 | 3
deal: New website | 1 | 4200 | Proposal | @9 | Me
  activity: Sent the proposal | @-2 | Email
deal: Booking system | 2 | 12800 | Qualified | @21 | Me
  activity: First meeting, liked the demo | @-15 | Meeting
deal: Menus for 12 hotels | 3 | 26500 | New | @40 | Partner
  activity: Asked for references | @-1 | Call
deal: Class schedule app | 4 | 3900 | Proposal | @-3 | Me
  activity: Waiting for an answer | @-5 | Note
deal: Loyalty cards | 1 | 1800 | Won | @-4 | Me
deal: Staff portal | 3 | 15400 | Won | @-34 | Partner
deal: Newsletter | 4 | 900 | Lost | @-12 | Me
"""),
("clients", "Business", "Client tracker", "A small client list with a board by stage, notes for each client, a sales forecast and a mark on who you haven't talked to in two weeks.", """
client = name | phone | value | stage
note = text | date
client: Ana Costa | 555-0110 | 1200 | Talking
  note: Wants a quote by Friday | @-2
client: Bruno Dias | 555-0121 | 800 | Lead
  note: Came from the fair | @-20
client: Clara Nunes | 555-0133 | 3500 | Won
  note: Signed | @-6
client: Diego Alves | 555-0148 | 2100 | Lead
  note: Call after lunch | @-1
client: Emma Stone | 555-0152 | 950 | Lost
  note: Chose someone else | @-30
"""),
("invoices", "Business", "Invoice tracker", "Invoices with their lines, hours and rates added up by themselves, and a clear list of who is late.", """
invoice = number | client | date | due_date | status
line = description | hours | rate
invoice: 2041 | Blue Oven Bakery | @-40 | @-10 | Sent
  line: Website design | 18 | 60
  line: Photos | 4 | 45
invoice: 2042 | Northside Clinic | @-12 | @18 | Sent
  line: Consulting | 10 | 80
invoice: 2043 | Harbor Hotels | @-2 | @28 | Draft
  line: Menu design | 25 | 55
invoice: 2040 | Pine Street Gym | @-60 | @-30 | Paid
  line: Logo | 12 | 60
"""),
("quotes", "Business", "Quote maker", "Quotes with items, discount and final price, and a warning when one expires before the client answers.", """
quote = client | email | phone | date | valid_until | status | discount
item = description | quantity | price
quote: Ana Costa | ana@example.com | 555-0110 | @-6 | @9 | Sent | 50
  item: Kitchen cabinet | 1 | 1450
  item: Shelves | 4 | 60
quote: Marcus Lee | marcus@example.com | 555-0145 | @-25 | @-5 | Sent | 0
  item: Office desk | 6 | 310
quote: Julia Reyes | julia@example.com | 555-0191 | @-1 | @14 | Draft | 100
  item: Bookcase | 2 | 520
"""),
("orders", "Business", "Order manager", "Orders for a small kitchen or workshop: what to make, for when, who paid, and what is late.", """
order = client | phone | pickup_date | status | paid
item = product | quantity | price
order: Ana Costa | 555-0110 | @1 | Making | yes
  item: Chocolate cake | 1 | 48
  item: Brownies | 12 | 2.5
order: Bruno Dias | 555-0121 | @3 | New | no
  item: Birthday cake | 1 | 65
order: Clara Nunes | 555-0133 | @-1 | Ready | yes
  item: Cupcakes | 24 | 3
order: Diego Alves | 555-0148 | @-8 | Delivered | yes
  item: Apple pie | 2 | 22
"""),
("inventory", "Business", "Inventory control", "Products with stock, cost and price. It shows what is running low, what the stock is worth and the profit of each item.", """
product = name | code | supplier | location | quantity | minimum | cost | price | category
product: Coffee beans 1 kg | CB-01 | Hill Farm | Shelf A | 6 | 10 | 11 | 19 | Product
product: Paper cups | PC-12 | PackCo | Shelf C | 850 | 300 | 0.06 | 0.15 | Packaging
product: Oat milk | OM-07 | Green Dairy | Fridge | 24 | 12 | 1.4 | 2.6 | Product
product: Filter papers | FP-03 | PackCo | Shelf C | 40 | 50 | 0.09 | 0.2 | Material
product: Gift mug | GM-09 | Clay Studio | Window | 18 | 5 | 6 | 14 | Product
"""),
("appointments", "Business", "Appointment book", "A calendar of appointments for a salon or a studio, with the day's list, prices and who missed.", """
appointment = client | phone | date | time | service | status | price
appointment: Ana Costa | 555-0110 | @0 | 09:30 | Haircut | Confirmed | 45
appointment: Emma Stone | 555-0152 | @0 | 11:00 | Color | Booked | 120
appointment: Julia Reyes | 555-0191 | @1 | 14:00 | Nails | Confirmed | 30
appointment: Clara Nunes | 555-0133 | @3 | 16:30 | Massage | Booked | 80
appointment: Diego Alves | 555-0148 | @-2 | 10:00 | Haircut | Done | 45
"""),
("projects", "Business", "Project tracker", "Projects with tasks, hours and budget, and a warning when one costs more than was agreed.", """
project = name | client | deadline | status | budget | hourly_rate
task = what | done
hours_log = what | date | hours
project: Bakery website | Blue Oven | @12 | Active | 4200 | 60
  task: Home page | yes
  task: Menu page | no
  task: Photos | no
  hours_log: Design | @-6 | 14
  hours_log: Pages | @-2 | 11
project: Clinic booking | Northside | @35 | Active | 1500 | 70
  task: Calendar | no
  hours_log: Research | @-9 | 24
project: Hotel menus | Harbor | @60 | Planned | 8000 | 55
"""),
("team", "Business", "Team tasks with login", "Each person signs in with an email and a password. Viewers look, editors add, and only admins see the overview and take care of the members.", ""),
("supabase", "Business", "Shared tasks with Supabase", "Accounts and tasks on the internet with Supabase: sign up, sign in, get a new password, and see the same list on any computer.", ""),
("firebase", "Business", "Shared tasks with Firebase", "Accounts and tasks on the internet with Firebase: sign up, sign in, get a new password, and see the same list on any computer.", ""),
("jobs", "Personal", "Job search tracker", "Every application on a board, with interviews, contacts and a reminder of who never answered.", """
application = company | role | salary | applied_date | contact | stage
interview = who | date | comments
application: Lumen Labs | Product designer | 78000 | @-20 | Rita | Applied
application: Harbor Hotels | Web designer | 64000 | @-9 | Julia | Interview
  interview: Julia Reyes | @2 | Bring the portfolio
application: Tiny Planet | Illustrator | 58000 | @-3 | Sam | Applied
application: Northwind | Design lead | 92000 | @-31 | Omar | Offer
  interview: Omar | @-7 | Went well
"""),
("money", "Money", "Personal budget", "What came in, what went out and where it went, month by month, with a chart for each category.", """
entry = description | amount | date | type | category
entry: Salary | 3200 | @-6 | Income | Work
entry: Rent | 1100 | @-5 | Expense | Home
entry: Groceries | 142.3 | @-4 | Expense | Food
entry: Train pass | 60 | @-4 | Expense | Transport
entry: Cinema | 24 | @-2 | Expense | Fun
entry: Pharmacy | 31.5 | @-1 | Expense | Health
entry: Dinner out | 48 | @-1 | Expense | Food
entry: Freelance logo | 350 | @-33 | Income | Work
entry: Groceries | 128 | @-35 | Expense | Food
"""),
("bills", "Money", "Bill reminder", "The bills of the month on a calendar, what is late, what is due this week and how much is left to pay.", """
bill = name | amount | due_date | category | paid
bill: Rent | 1100 | @4 | Home | no
bill: Internet | 45 | @2 | Home | no
bill: Credit card | 380.4 | @-2 | Card | no
bill: Music | 11 | @9 | Subscription | no
bill: Electricity | 72.9 | @-6 | Home | yes
bill: Car tax | 210 | @20 | Tax | no
"""),
("calculator", "Money", "Loan calculator", "How much a loan really costs: the payment each month, the total and the interest, updated while you type.", ""),
("todo", "Personal", "To-do list", "Today, late and coming up. A simple list of tasks with days, and boxes to tick.", """
task = what | details | day | done
task: Water the plants |  | @0 | no
task: Call the bank | About the card | @-1 | no
task: Buy a gift for Ana | She likes tea | @2 | no
task: Book the dentist |  | @0 | yes
task: Clean the desk |  | @5 | no
"""),
("kanban", "Personal", "Kanban board", "Tasks as cards to drag from To do to Done, with priorities and deadlines.", """
task = title | details | deadline | status | priority
task: Write the home page |  | @2 | Doing | High
task: Choose the photos |  | @4 | To do | Normal
task: Fix the contact form |  | @-1 | Doing | High
task: Send the invoice |  | @1 | To do | Normal
task: Buy the domain |  | @-5 | Done | Low
"""),
("notes", "Personal", "Private notes", "A notebook with folders, search and pinned notes, kept encrypted on your own computer.", """
note = title | text | date | folder | pinned
note: Ideas for the shop | A corner with books and good light. Ask Ana about the shelves. | @-1 | Ideas | yes
note: Wi-Fi for guests | Network: Garden. The password is on the fridge. | @-12 | Personal | no
note: Meeting with Julia | She wants the menus before summer. | @-3 | Work | no
note: Gift list | Tea, a plant, the blue notebook. | @-7 | Personal | no
"""),
("habits", "Personal", "Habit tracker", "Check in each day and see which habits are on track this week, with a calendar of the whole history.", """
habit = name | reason | times_a_week
check_in = date
habit: Read 20 pages | Sleep better | 5
  check_in: @0
  check_in: @-1
  check_in: @-2
  check_in: @-4
  check_in: @-5
habit: Walk | Fresh air | 4
  check_in: @-1
  check_in: @-3
habit: No phone in bed | Rest | 6
  check_in: @0
  check_in: @-2
"""),
("chores", "Home", "Chore planner", "Who does what at home, how often, and what is due today.", """
chore = what | who | room | every_days
time = date | who_did_it
chore: Vacuum | Parent | Living room | 7
  time: @-9 | Leo
chore: Wash the dishes | Anyone | Kitchen | 1
  time: @0 | Mia
chore: Clean the bathroom | Parent | Bathroom | 7
  time: @-3 | Leo
chore: Water the garden | Child | Outside | 2
"""),
("shopping", "Home", "Shopping list", "The list for the market, by aisle, with boxes to tick and the total so far.", """
item = name | quantity | aisle | bought | price
item: Tomatoes | 6 | Produce | no | 3.2
item: Bread | 1 | Bakery | yes | 4
item: Milk | 2 | Dairy | no | 2.8
item: Rice | 1 | Pantry | no | 5.5
item: Dish soap | 1 | Cleaning | yes | 2.1
"""),
("meals", "Home", "Meal planner", "The meals of the week on a calendar and the groceries they need.", """
meal = dish | date | when | cooked
grocery = item | quantity | have_it
meal: Lentil soup | @0 | Dinner | no
meal: Pasta with pesto | @1 | Dinner | no
meal: Tacos | @2 | Lunch | no
meal: Pancakes | @-1 | Breakfast | yes
grocery: Lentils | 500 g | yes
grocery: Basil | 1 bunch | no
grocery: Tortillas | 12 | no
"""),
("recipes", "Home", "Recipe box", "Your recipes with ingredients, time and favorites, and a list of the ones ready in 30 minutes.", """
recipe = name | minutes | servings | description | type | favorite
ingredient = name | quantity
recipe: Tomato pasta | 25 | 2 | Cook the garlic slowly, add the tomatoes, then the pasta. | Main | yes
  ingredient: Pasta | 200 g
  ingredient: Tomatoes | 6
recipe: Banana bread | 70 | 8 | Use very ripe bananas. | Dessert | yes
  ingredient: Bananas | 3
recipe: Green salad | 10 | 2 | Lemon, oil and salt. | Side | no
"""),
("plants", "Home", "Plant care", "Which plants are thirsty today, by how often each one likes water.", """
plant = name | place | light | every_days
watering = date
plant: Monstera | Living room | Medium | 7
  watering: @-8
plant: Basil | Kitchen | High | 2
  watering: @-1
plant: Snake plant | Bedroom | Low | 20
  watering: @-6
plant: Fern | Bathroom | Medium | 3
  watering: @-5
"""),
("pets", "Home", "Pet health record", "Vaccines, vet visits and birthdays of your pets, with what is coming and what is late.", """
pet = name | birthday | breed | animal
vaccine = name | date | next_date | renewed
vet_visit = pet_name | date | reason | cost
pet: rio | 2021-05-04 | Tuxedo | Cat
  vaccine: Rabies | @-340 | @25 | no
pet: Bento | 2019-09-12 | Beagle | Dog
  vaccine: Distemper | @-380 | @-15 | no
vet_visit: rio | @-40 | Yearly check | 60
"""),
("belongings", "Home", "Home inventory", "What you own, where it is, until when it has a warranty and who borrowed it.", """
belonging = name | brand | store | bought_date | warranty_date | room | price | lent_to
belonging: Laptop | Lumen | City Tech | @-400 | @20 | Office | 1190 | 
belonging: Drill | Forte | Tool Barn | @-200 | @500 | Garage | 89 | Bruno
belonging: Coffee maker | Moka | Home Shop | @-900 | @-170 | Kitchen | 130 | 
belonging: Camera | Optik | City Tech | @-100 | @630 | Bedroom | 640 | Ana
"""),
("books", "Personal", "Reading list", "Books to read, being read and finished, with your rating and the quotes you want to keep.", """
book = title | author | pages | finished_date | status | rating
quote = text | page
book: The Night Garden | L. Moreau | 320 | @-20 | Finished | 9
  quote: The dark was only a room with the lamp off. | 112
book: Small Machines | T. Okafor | 210 |  | Reading | 
book: Salt and Paper | I. Lind | 280 |  | Want to read | 
book: A Year of Bread | M. Rossi | 190 | @-70 | Finished | 7
"""),
("studies", "Personal", "Study planner", "Subjects with grades and study hours, homework with deadlines, and a warning on the subjects at risk.", """
subject = name | teacher
exam = topic | date | grade
session = topic | date | hours
homework = what | deadline | subject_name | done
subject: Biology | Ms. Hart
  exam: Cells | @-20 | 8.5
  session: Genetics | @-2 | 2
subject: Math | Mr. Silva
  exam: Functions | @-14 | 5
  session: Derivatives | @-1 | 1.5
homework: Lab report | @2 | Biology | no
homework: Exercise list 4 | @-1 | Math | no
"""),
("workouts", "Health", "Workout log", "Workouts of the week with sets, reps and weight, and how the volume grows.", """
workout = name | date | minutes | type
exercise = name | sets | reps | weight
workout: Legs | @-1 | 55 | Strength
  exercise: Squat | 4 | 8 | 60
  exercise: Leg press | 3 | 12 | 100
workout: Morning run | @-3 | 32 | Running
workout: Upper body | @-5 | 50 | Strength
  exercise: Bench press | 4 | 8 | 45
workout: Yoga | @-9 | 40 | Yoga
"""),
("health", "Health", "Health log", "Symptoms, medicines and doctor visits in one private place, ready to show in the next appointment.", """
symptom = what | date | time | possible_cause | how_strong
medicine = name | dose | schedule | end_date
visit = doctor | date | reason
symptom: Headache | @-1 | 15:00 | Little sleep | 6
symptom: Back pain | @-4 | 09:00 | Long day sitting | 7
symptom: Headache | @-9 | 18:30 | Bright screen | 4
medicine: Vitamin D | 1 pill | Morning | @60
visit: Dr. Amaral | @12 | Yearly check
"""),
("trips", "Personal", "Trip planner", "Trips with budget and expenses, a packing list and the plan of each day.", """
trip = place | start_date | end_date | budget | status
expense = what | amount | date | type
packing_item = what | quantity | packed
plan = what | date | time | address
trip: Lisbon | @20 | @27 | 1500 | Booked
  expense: Flights | 420 | @-10 | Transport
  expense: Hotel | 610 | @-8 | Hotel
trip: Kyoto | @200 | @214 | 3800 | Idea
packing_item: Shirts | 5 | no
packing_item: Charger | 1 | yes
plan: Tram 28 | @21 | 10:00 | Martim Moniz
plan: Pastries in Belém | @22 | 16:00 | Belém
"""),
("launch", "Landing pages", "Product launch page", "A dark page for a product that is coming: a glowing headline, a waiting list kept in Supabase, plans with a yearly discount and questions that open.", ""),
("cafe", "Landing pages", "Café website", "A warm page for a place on the corner, with a drawn cup of coffee, a menu in tabs, the address and the hours.", ""),
("portfolio", "Landing pages", "Designer portfolio", "Huge type, projects in a colorful grid that filters by kind of work, and a second page about the person.", ""),
("landing", "Landing pages", "Studio page", "A page with a layout of its own: a colorful header, a grid of numbers, plans with a yearly discount and questions that open.", ""),
("gallery", "Design", "Media library", "Photos, videos and music kept inside the encrypted data, in albums. Add a picture and see it in the grid.", ""),
("hello", "First steps", "Hello World", "The smallest app there is: one screen and one text.", ""),
("weather", "Online services", "Weather", "Looks for a city and shows the weather of the next days, asking a free service on the internet.", ""),
("assistant", "Online services", "Chat with Claude", "A chat with Claude that keeps the conversations on your computer. It asks for your own key when it is installed.", ""),
("whatsapp", "Online services", "WhatsApp desk", "Receives and answers messages of the WhatsApp Business service, checking that each one is genuine.", """
contact = name | phone
message = text | date | direction | seen
contact: Ana Costa | 15550110
  message: Hi, is the cake ready? | @0 | received | no
contact: Bruno Dias | 15550121
  message: See you tomorrow! | @-1 | sent | yes
"""),
("facebook", "Online services", "Page posts", "Writes drafts and publishes them on a Facebook page.", """
draft = message | link | posted
draft: We open on Saturday at 9. Come for coffee! |  | no
draft: Thank you for the first hundred visits. |  | yes
"""),
("api", "Online services", "Tasks API", "An app that answers other programs on your computer: it lists, creates, changes and deletes tasks over HTTP.", """
task = title | due_date | done
task: Renew the certificate | @5 | no
task: Clean the logs | @-1 | no
task: Update the docs | @-3 | yes
"""),
]
# These need what a page can't have: keys, or answering other programs.
LIMITED = {
    "supabase": "Here you can see the first screen. Signing in needs the installed rio and your own Supabase project.",
    "firebase": "Here you can see the first screen. Signing in needs the installed rio and your own Firebase project.",
    "launch": "Joining the list needs your own Supabase project. Everything else works right here.",
    "assistant": "Here you can see the screens. Sending messages needs the installed rio and your own key.",
    "whatsapp": "Here you can see the screens. Talking to WhatsApp needs the installed rio and your own keys.",
    "facebook": "Here you can see the screens. Publishing needs the installed rio and your own key.",
    "api": "Here you can see the screen. Answering other programs needs the installed rio.",
}

PEOPLE = """
client = name | phone | value | stage | since_date
client: Ana Costa | 555-0110 | 1200 | Talking | @-12
client: Bruno Dias | 555-0121 | 800 | Lead | @-3
client: Clara Nunes | 555-0133 | 3500 | Won | @-40
client: Diego Alves | 555-0148 | 2100 | Lead | @-1
"""
CLIENT = '''app "Clients"
  currency: USD

data client
  name, phone, since_date
  value: money
  stage: Lead, Talking, Won

'''

# (name, group, title, one line, what to know, table of options, sample, code, least height)
COMPONENTS = [
("table", "Records", "Table", "Records in rows, with a button to add, and a form that opens when a row is clicked.",
 "Name the data and, in parentheses, the fields to show. The first one is the title of the row. Boxes can be ticked right in the row, and calculations work like any field.",
 [("`table: client`", "Every field"), ("`table: client(name, stage)`", "Only these fields, in this order"), ("`… where stage == Won`", "Only some records"), ("`sort: value down`", "The order. `down` starts from the greatest"), ("`search: name, phone`", "A search box for those fields"), ("`highlight: late`", "Marks the records where a calculation is true"), ("`click: choose`", "Runs an action with the record instead of opening its form")],
 PEOPLE, CLIENT + '''screen "Clients"
  table: client(name, phone, value, stage)
  search: name
  sort: value down
''', 260),
("board", "Records", "Board", "Columns of cards to drag between, like a kanban or a sales pipeline.",
 "The field after `by` has to be a choice, and each option becomes a column. Dragging a card changes the record.",
 [("`board: task by status`", "One column for each option of `status`"), ("`board: deal(title, value) by stage`", "What each card shows. The first one is the title"), ("`… where stage != Lost`", "Leaves some records out"), ("`sort: due_date`", "The order of the cards")],
 PEOPLE, CLIENT + '''screen "Pipeline"
  board: client(name, value) by stage
''', 320),
("cards", "Records", "Cards", "The same records as a table, as cards in a grid.",
 "Good for notes, recipes and anything with a longer text. It takes the same lines as a table.",
 [("`cards: note(title, text)`", "What each card shows"), ("`search: title`", "A search box"), ("`sort: date down`", "The order"), ("`highlight: pinned`", "Marks some of the cards"), ("`click: choose`", "Runs an action with the record")],
 """
note = title | text | date
note: Ideas for the shop | A corner with books and good light. | @-1
note: Guests on Friday | Buy bread, cheese and olives. | @-3
note: Meeting with Julia | She wants the menus before summer. | @-5
""", '''app "Notes"

data note
  title, text, date

screen "Notes"
  cards: note(title, text)
  search: title, text
  sort: date down
''', 240),
("calendar", "Records", "Calendar", "A month, with each record on its day.",
 "The field after `by` has to be a date. Clicking a day adds a record on it, and clicking a record opens it.",
 [("`calendar: bill by due_date`", "Each bill on the day it is due"), ("`calendar: bill(name, amount) by due_date`", "What is written on the day"), ("`… where not paid`", "Only some records")],
 """
bill = name | amount | due_date
bill: Rent | 1100 | @2
bill: Internet | 45 | @5
bill: Card | 380 | @-4
""", '''app "Bills"
  currency: USD

data bill
  name, amount, due_date

screen "Calendar"
  calendar: bill(name, amount) by due_date
''', 420),
("form", "Records", "Form", "The form to add or change a record, placed anywhere on the screen.",
 "Tables, boards, cards and calendars already open the right form. Use this one when the form should be part of the screen. The fields come from `data`, each with the right control.",
 [("`form: client`", "A form to add a client"), ("`form: chosen`", "A form to change the record in a state"), ("`open new client(name: \"Ana\")`", "Inside an action: opens the form in a window, already filled")],
 "", '''app "Guest book"

data guest
  name, email, message_text
  coming: Yes, No, Maybe

screen "Welcome"
  form: guest
  table: guest(name, coming)
''', 420),
("number", "Numbers", "Number", "A value in large type, for what matters most on the screen.",
 "Give it a title and any calculation, or the name of a `total`. When the app has a `currency`, money looks like money.",
 [("`number: forecast`", "Shows a `total`, with its name as the title"), ("`number: \"Open\", count(task where not done)`", "A title and a calculation"), ("`sum`, `count`, `average`, `min`, `max`", "What can be calculated over many records")],
 PEOPLE, CLIENT + '''total forecast = sum(client.value where stage != Won)

screen "Summary"
  row
    number: forecast
    number: "Clients", count(client)
    number: "Average sale", money(average(client.value))
''', 130),
("chart", "Numbers", "Chart", "One bar for each group, to compare at a glance.",
 "Say what to add up and by what. Dates can be grouped with `month(date)` or `year(date)`.",
 [("`chart: sum(entry.amount) by category`", "Adds a field for each group"), ("`chart: count(client) by stage`", "Counts the records of each group"), ("`chart: sum(sale.total) by month(date)`", "One bar for each month")],
 """
entry = what | amount | category
entry: Groceries | 320 | Food
entry: Dinner | 85 | Food
entry: Rent | 1100 | Home
entry: Train | 60 | Transport
entry: Cinema | 42 | Fun
""", '''app "Spending"
  currency: USD

data entry
  what, amount
  category: Food, Home, Transport, Fun

screen "Where it goes"
  chart: sum(entry.amount) by category
''', 230),
("text", "Text and media", "Text", "Titles, subtitles and texts, fixed or calculated.",
 "Join texts, numbers and dates with `+`. The size, the color and everything else comes after `with`.",
 [("`title: \"Hi\"`", "The largest one"), ("`subtitle: \"Today\"`", "A smaller title"), ("`text: \"Total: \" + money(x)`", "Any calculation"), ("`text: note with color: muted, size: 13`", "How it looks"), ("`code: value`", "Fixed width, exactly as it is. Lists are shown as JSON")],
 "", '''app "Texts"

state cups = 3

screen "Texts"
  title: "Good morning"
  subtitle: "Your day so far"
  text: "You had " + cups + " cups of coffee."
  text: "That is " + cups * 80 + " mg of caffeine." with color: muted
  code: {cups: cups, last: "10:40"}
''', 230),
("image", "Text and media", "Image, video and audio", "Pictures, videos and sounds: from the data, from a file or from the internet.",
 "A field named `photo`, `picture`, `video` or `audio` keeps the file inside the encrypted data. Choose a picture from your computer to try it. Here it never leaves this page.",
 [("`image: p.photo`", "A field of a record"), ("`image: \"logo.png\"`", "A file next to the app"), ("`image: \"https://…\"`", "An address, listed in `connects`"), ("`video: c.film`, `audio: s.sound`", "The same, with controls to play")],
 "", '''app "Pictures"

state picture = empty

screen "Pictures"
  upload: picture
  if picture
    image: picture with max_height: 260, radius: 12
  else
    text: "Choose a picture to see it here." with color: muted
''', 150),
("link", "Text and media", "Link", "Opens an address, or another screen of the app.",
 "When the text after `to` is the name of a screen, the link goes to it. Otherwise it is an address.",
 [("`link: \"Help\" to \"Help\"`", "Goes to the screen named Help"), ("`link: \"Site\" to \"https://example.com\"`", "Opens the browser"), ("`link: \"Write\" to \"mailto:me@example.com\"`", "Opens the email program"), ("`go \"Help\"`", "The same as a step, inside an action")],
 "", '''app "Links"

screen "Home"
  text: "Nothing here yet."
  link: "Read the help" to "Help"

screen "Help"
  text: "You found it."
  link: "Go back" to "Home"
''', 160),
("button", "Controls", "Button", "Does something when it is clicked.",
 "A single step goes after `do`. More than one goes indented under the button, or in an `action` with a name.",
 [("`button: \"Save\" do save()`", "Runs an action"), ("`button: \"More\" do cups += 1`", "Runs one step"), ("`button: \"Delete\" with background: danger`", "Another look"), ("`box do choose(c)`", "Any part can be clicked, not only buttons")],
 "", '''app "Counter"

state cups = 0

screen "Counter"
  number: "Cups today", cups
  row
    button: "One more" do cups += 1
    button: "Start over" with background: panel, color: ink, border: 1px solid line
      cups = 0
      show "A fresh start"
''', 170),
("input", "Controls", "Input and text area", "Fields to type in. What is typed goes to a state, and the screen follows.",
 "`input` has one line and `area` has many. With `do`, an input runs something when Enter is pressed.",
 [("`input: search, \"Search\"`", "Fills the state `search`. The text is the hint"), ("`input: city, \"City\" do look()`", "Runs an action with Enter"), ("`area: draft, \"Message\"`", "Many lines"), ("`state amount = 0`", "A state that starts as a number stays a number")],
 "", '''app "Tip"
  currency: USD

state bill = 80
state people = 2

screen "Split the bill"
  grid: 2
    column
      text: "Bill" with color: muted
      input: bill
    column
      text: "People" with color: muted
      input: people
  number: "Each one pays, with 10% tip", money(bill * 1.1 / max(people, 1))
''', 200),
("check", "Controls", "Check box", "A box that turns something on or off.",
 "The state becomes `yes` or `no`, ready to use in `if` and in filters. For a box saved in a record, give the field the options `no, yes`.",
 [("`check: only_open, \"Only open\"`", "Changes the state `only_open`"), ("`check: dark, \"Dark\" do save()`", "Also runs something when it changes"), ("`done: no, yes`", "In `data`: a box kept in each record")],
 """
task = title | done
task: Water the plants | no
task: Book the dentist | yes
task: Call Ana | no
""", '''app "Tasks"

data task
  title
  done: no, yes

state only_open = yes

screen "Tasks"
  check: only_open, "Only what is left"
  table: task(title, done) where not only_open or not done
''', 240),
("select", "Controls", "Select", "A choice from a list, or from your records.",
 "The options come from a list written there, or from the records of a data.",
 [("`select: city from [\"rio\", \"Lisbon\"]`", "A list"), ("`select: chosen from client`", "One of the records. The state holds the whole record"), ("`select: plan from plans() do update()`", "Runs something when it changes")],
 PEOPLE, CLIENT + '''state chosen = empty

screen "Look up"
  select: chosen from client
  if chosen
    box
      subtitle: chosen.name
      text: chosen.phone + " · " + chosen.stage
      text: money(chosen.value) with weight: 700
''', 220),
("upload", "Controls", "Upload", "Lets the person choose a file.",
 "The state gets the file. Inside an action, `read_file(file)` gives its text, and `parse_csv` turns a spreadsheet into a list.",
 [("`upload: document`", "Fills the state `document`"), ("`read_file(document)`", "The text of the file"), ("`parse_csv(read_file(document))`", "A list with one item for each row"), ("`upload: document do import()`", "Runs an action once it is chosen")],
 "", '''app "Reader"

state document = empty
state content = ""

action load()
  content = slice(read_file(document), 0, 400)

screen "Reader"
  text: "Choose a text file from your computer."
  upload: document do load()
  if content
    code: content
''', 150),
("row", "Layout", "Row, column and box", "Put parts side by side, stacked, or inside a card.",
 "Parts go indented under them, one inside another as much as you like. `space` pushes what comes after it to the end, and `divider` draws a line.",
 [("`row`", "Side by side"), ("`column`", "Stacked"), ("`box`", "A card"), ("`row with justify: space-between, align: center`", "Any setting of CSS flexbox"), ("`space`, `divider`", "An empty space, and a line")],
 "", '''app "Layout"

screen "Order"
  box
    row with align: center
      subtitle: "Order 1042"
      space
      text: "Paid" with background: highlight, padding: 2 10, radius: 20
    divider
    row
      column
        text: "2 × Coffee"
        text: "1 × Cake"
      space
      text: "$14.50" with weight: 700
''', 210),
("grid", "Layout", "Grid", "Columns of the same size, or of the sizes you want.",
 "`grid: 3` makes three columns. For anything else, `columns` takes what CSS grid takes, and a prefix changes it in narrow windows.",
 [("`grid: 3`", "Three equal columns"), ("`grid with columns: \"2fr 1fr\"`", "One column twice as wide"), ("`grid with columns: \"repeat(auto-fill, minmax(200px, 1fr))\"`", "As many as fit"), ("`phone_columns: \"1fr\"`", "In a narrow window"), ("`grid_column: span 2`", "In a part: takes two columns")],
 "", '''app "Grid"

screen "Grid"
  grid with columns: "2fr 1fr 1fr", gap: 12
    box with background: accent, color: white
      subtitle: "Wide"
    box
      text: "One"
    box
      text: "Two"
    box with grid_column: span 3
      text: "The whole width"
''', 200),
("dialog", "Layout", "Dialog", "A window over the screen, open while a state is true.",
 "Put any part inside. Closing it turns the state off by itself.",
 [("`dialog: adding, \"New client\"`", "Open while `adding` is true"), ("`dialog: chosen, chosen.name`", "Open while there is a chosen record"), ("`adding = no`", "As a step: closes it")],
 "", '''app "Dialog"

state open_it = no
state answer = "Nothing yet"

screen "Dialog"
  button: "Ask me" do open_it = yes
  text: answer with color: muted
  dialog: open_it, "Coffee or tea?"
    text: "Choose with care."
    row
      button: "Coffee"
        answer = "Coffee it is"
        open_it = no
      button: "Tea"
        answer = "Tea it is"
        open_it = no
''', 300),
("screen", "Layout", "Screens and tabs", "Each screen is a tab. Hidden ones open from a link or an action.",
 "An app can have as many screens as it needs. The tabs can sit at the top, on the side, or be hidden.",
 [("`screen \"Clients\"`", "A tab"), ("`screen \"Details\" hidden`", "No tab. Opened with `go`"), ("`go \"Details\"`", "Opens a screen, inside an action"), ("`tabs: side`", "Under `theme`: `top`, `side` or `hidden`"), ("`screen \"Home\" with max_width: 720`", "Settings for the whole screen")],
 "", '''app "Tabs"

theme
  tabs: side

screen "Today"
  title: "Today"
  text: "Three things to do."

screen "Week"
  title: "Week"
  text: "A quiet one."

screen "About"
  title: "About"
''', 200),
("if", "Logic", "If", "Shows parts only in some cases.",
 "Works with states, records and any calculation. In a single value, use `if … then … else`.",
 [("`if chosen`", "When it isn't empty, zero or no"), ("`else if`, `else`", "The other cases"), ("`text: if late then \"Late\" else \"On time\"`", "Inside a value"), ("`and`, `or`, `not`, `in`", "Combine conditions")],
 "", '''app "Water"

state glasses = 5

screen "Water"
  number: "Glasses", glasses
  row
    button: "Drink" do glasses += 1
    button: "Reset" do glasses = 0
  if glasses >= 8
    text: "Well done. That is enough for today." with color: accent, weight: 600
  else if glasses >= 4
    text: "Halfway there."
  else
    text: "Your plants drank more than you."
''', 200),
("for", "Logic", "For", "Repeats parts for each record or each item of a list.",
 "Use it when a table or cards aren't what you want and you need a layout of your own.",
 [("`for c in client`", "Each record"), ("`for c in client where stage == Won sort name limit 5`", "Only some, in order"), ("`for n in range(5)`", "From 1 to 5"), ("`for i in [\"a\", \"b\"]`", "Each item of a list")],
 PEOPLE, CLIENT + '''screen "Best clients"
  for c in client sort value down limit 3
    box
      row with align: center
        column with gap: 0
          text: c.name with weight: 600
          text: c.stage with color: muted, size: 13
        space
        text: money(c.value) with size: 20
''', 260),
("action", "Logic", "Action", "Steps that change something: records, states, or what is on the screen.",
 "Give it a name and what it needs. `stop` ends it with a message, and `show` tells that it worked.",
 [("`action sell(item, quantity)`", "A name and what it gets"), ("`item.stock -= quantity`", "Changes a record"), ("`add sale(product: item)`", "Creates a record"), ("`delete item`", "Deletes a record"), ("`stop \"Only 2 left.\"`", "Ends, and shows why"), ("`every 10 minutes`", "Steps that run by themselves, in the installed rio")],
 """
product = name | price | stock
product: Coffee beans | 19 | 2
product: Gift mug | 14 | 5
""", '''app "Shop"
  currency: USD

data product
  name, price, stock

action sell(p)
  if p.stock < 1
    stop "No more " + p.name + "."
  p.stock -= 1
  show "Sold one " + p.name

screen "Shop"
  for p in product
    row with align: center
      text: p.name + ", " + money(p.price)
      text: p.stock + " left" with color: muted
      space
      button: "Sell" do sell(p)
''', 190),
("style", "Looks", "Style", "A name for a look, to use in many places.",
 "A setting is any CSS property, with `_` in place of `-`. A prefix says when it applies.",
 [("`box as card`", "Uses the style `card`"), ("`box as card, chosen if c == picked`", "A second style, only in some cases"), ("`hover_transform`, `focus_…`, `active_…`", "When the mouse is over, and so on"), ("`dark_background`", "Only in the dark look"), ("`phone_padding`", "Only in narrow windows")],
 "", '''app "Styles"

style card
  padding: 22
  radius: 16
  background: "linear-gradient(135deg, #3a3f86, #6d74d8)"
  color: white
  transition: "opacity .2s"
  hover_opacity: 0.85

style badge
  background: #f4bd57
  color: #23265c
  padding: 2 10
  radius: 20
  size: 12
  weight: 700

screen "Styles"
  grid: 2
    box as card
      text: "New" as badge with align: center, width: 52
      subtitle: "Point here"
    box as card
      subtitle: "And here"
''', 190),
("theme", "Looks", "Theme", "The colors, the font and the shape of the whole app.",
 "Change a few settings and every part follows. The app keeps a light and a dark look unless you allow only one.",
 [("`accent`, `background`, `panel`, `text`, `line`", "Colors"), ("`button`, `button_text`", "The main button"), ("`font`, `size`", "Letters"), ("`radius`", "How round the corners are"), ("`width`", "The most the content can be wide"), ("`mode: dark`", "Only the dark look"), ("`tabs: side`", "Where the tabs go")],
 PEOPLE, '''app "Midnight"
  currency: USD

theme
  mode: dark
  background: #14162e
  panel: #1f2247
  line: #34386b
  text: #f3efe6
  accent: #f4bd57
  button: #f4bd57
  button_text: #14162e
  radius: 14
  font: "Georgia, serif"

data client
  name, phone, since_date
  value: money
  stage: Lead, Talking, Won

screen "Clients"
  number: "All together", money(sum(client.value))
  table: client(name, stage, value)
''', 300),
]
