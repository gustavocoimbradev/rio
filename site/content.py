"""What the site says about each example and each component, with the sample records they open with.

Samples: "kind = fields" gives the order of the values, and "kind: values" is one record. A record
indented under another belongs to it. @-3 is a date three days ago, and @file:sea.mp3 is a file of site/media.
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
company: Tiny Planet Toys | tinyplanet.example | 555-0163 | Small
company: Lumen Labs | lumen.example | 555-0178 | Medium
person: Rita Moss | Founder | rita@tinyplanet.example | 555-0164 | 5
person: Omar Aziz | Marketing | omar@lumen.example | 555-0179 | 6
person: Sofia Lind | Reception | sofia@pinestreet.example | 555-0128 | 4
deal: Online toy shop | 5 | 9600 | Qualified | @16 | Partner
  activity: Sent examples of other shops | @-3 | Email
deal: Product videos | 6 | 7400 | New | @30 | Me
  activity: Met at the design fair | @-4 | Meeting
deal: Brand book | 6 | 5200 | Won | @-9 | Me
deal: Gift catalog | 5 | 2300 | Won | @-65 | Partner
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
client: Felix Young | 555-0166 | 1700 | Talking
  note: Loved the second version | @-3
client: Grace Kim | 555-0171 | 2600 | Won
  note: Paid the first half | @-9
client: Hugo Martin | 555-0183 | 600 | Lead
  note: Found us online | @-5
client: Iris Lopes | 555-0194 | 4300 | Talking
  note: Decides next Monday | @-1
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
invoice: 2044 | Lumen Labs | @-20 | @10 | Sent
  line: Product videos | 14 | 70
invoice: 2039 | Harbor Hotels | @-85 | @-55 | Paid
  line: Photos of the rooms | 16 | 65
invoice: 2038 | Blue Oven Bakery | @-110 | @-80 | Paid
  line: Packaging | 20 | 55
invoice: 2045 | Tiny Planet Toys | @-1 | @29 | Draft
  line: Catalog | 9 | 60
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
quote: Diego Alves | diego@example.com | 555-0148 | @-18 | @12 | Accepted | 80
  item: Dining table | 1 | 1280
  item: Chairs | 6 | 140
quote: Clara Nunes | clara@example.com | 555-0133 | @-30 | @0 | Accepted | 0
  item: Wardrobe | 1 | 1950
quote: Hugo Martin | hugo@example.com | 555-0183 | @-22 | @-2 | Refused | 0
  item: Bunk bed | 1 | 890
quote: Grace Kim | grace@example.com | 555-0171 | @-3 | @12 | Sent | 40
  item: Reception desk | 1 | 2100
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
order: Grace Kim | 555-0171 | @2 | New | yes
  item: Cinnamon rolls | 18 | 3.5
order: Felix Young | 555-0166 | @0 | Making | no
  item: Carrot cake | 1 | 42
order: Iris Lopes | 555-0194 | @0 | Ready | yes
  item: Cookies | 40 | 1.5
order: Hugo Martin | 555-0183 | @-4 | Delivered | yes
  item: Lemon tart | 2 | 26
order: Emma Stone | 555-0152 | @6 | New | no
  item: Wedding cake | 1 | 280
"""),
("inventory", "Business", "Inventory control", "Products with stock, cost and price. It shows what is running low, what the stock is worth and the profit of each item.", """
product = name | code | supplier | location | quantity | minimum | cost | price | category
product: Coffee beans 1 kg | CB-01 | Hill Farm | Shelf A | 6 | 10 | 11 | 19 | Product
product: Paper cups | PC-12 | PackCo | Shelf C | 850 | 300 | 0.06 | 0.15 | Packaging
product: Oat milk | OM-07 | Green Dairy | Fridge | 24 | 12 | 1.4 | 2.6 | Product
product: Filter papers | FP-03 | PackCo | Shelf C | 40 | 50 | 0.09 | 0.2 | Material
product: Gift mug | GM-09 | Clay Studio | Window | 18 | 5 | 6 | 14 | Product
product: Green tea | GT-02 | Hill Farm | Shelf A | 31 | 15 | 4.5 | 9 | Product
product: Kraft bags | KB-21 | PackCo | Shelf B | 420 | 200 | 0.1 | 0.25 | Packaging
product: Croissants | CR-05 | Blue Oven | Counter | 9 | 20 | 1.1 | 2.9 | Product
product: Cleaning tablets | CT-08 | Forte | Shelf D | 60 | 25 | 0.4 | 0.9 | Material
"""),
("appointments", "Business", "Appointment book", "A calendar of appointments for a salon or a studio, with the day's list, prices and who missed.", """
appointment = client | phone | date | time | service | status | price
appointment: Ana Costa | 555-0110 | @0 | 09:30 | Haircut | Confirmed | 45
appointment: Emma Stone | 555-0152 | @0 | 11:00 | Color | Booked | 120
appointment: Julia Reyes | 555-0191 | @1 | 14:00 | Nails | Confirmed | 30
appointment: Clara Nunes | 555-0133 | @3 | 16:30 | Massage | Booked | 80
appointment: Diego Alves | 555-0148 | @-2 | 10:00 | Haircut | Done | 45
appointment: Felix Young | 555-0166 | @0 | 14:30 | Haircut | Booked | 45
appointment: Iris Lopes | 555-0194 | @0 | 16:00 | Nails | Confirmed | 30
appointment: Grace Kim | 555-0171 | @-1 | 15:00 | Color | Done | 120
appointment: Rita Moss | 555-0164 | @-3 | 11:00 | Massage | Done | 80
appointment: Hugo Martin | 555-0183 | @-6 | 09:00 | Haircut | Done | 45
appointment: Sofia Lind | 555-0128 | @5 | 10:30 | Color | Booked | 120
appointment: Omar Aziz | 555-0179 | @7 | 13:00 | Massage | Confirmed | 80
appointment: Clara Nunes | 555-0133 | @-10 | 17:00 | Nails | Done | 30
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
project: Toy catalog | Tiny Planet | @5 | Waiting | 2600 | 50
  task: Photos of the toys | yes
  task: Prices from the client | no
  hours_log: Layout | @-11 | 18
project: Gym schedule | Pine Street | @-8 | Finished | 3900 | 65
  task: Launch | yes
  hours_log: App | @-32 | 30
  hours_log: Changes | @-14 | 12
project: Product videos | Lumen Labs | @28 | Active | 7400 | 80
  task: Script | yes
  task: Filming | no
  hours_log: Script | @-4 | 9
"""),
("team", "Business", "Team tasks with login", "Each person signs in with an email and a password. Viewers look, editors add, and only admins see the overview and take care of the members.", """
member = name | email | password | role
task = title | member | due_date | stage
member: Ana Costa | ana@example.com | demo1234 | Admin
member: Bruno Dias | bruno@example.com | demo1234 | Editor
member: Clara Nunes | clara@example.com | demo1234 | Viewer
task: Prepare the spring menu | 1 | @3 | Doing
task: Photos of the new room | 2 | @-1 | Doing
task: Answer the reviews | 2 | @1 | To do
task: Order the flowers | 3 | @5 | To do
task: Update the prices | 1 | @-4 | To do
task: Train the new team | 3 | @-9 | Done
task: Paint the sign | 2 | @-6 | Done
"""),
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
application: Blue Oven | Brand designer | 52000 |  | Ana | Interested
application: Clay Studio | Art director | 88000 |  | Iris | Interested
application: Pine Street | Product designer | 71000 | @-6 | Sofia | Interview
  interview: Sofia Lind | @4 | Talk about the mobile app
application: City Tech | UX designer | 69000 | @-26 | Hugo | Applied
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
entry: Water and power | 96.4 | @-3 | Expense | Home
entry: Birthday gift | 35 | @-3 | Expense | Fun
entry: Bakery | 12.8 | @0 | Expense | Food
entry: Salary | 3200 | @-37 | Income | Work
entry: Rent | 1100 | @-36 | Expense | Home
entry: Concert | 55 | @-40 | Expense | Fun
entry: Salary | 3200 | @-67 | Income | Work
entry: Rent | 1100 | @-66 | Expense | Home
entry: Groceries | 210 | @-62 | Expense | Food
entry: Dentist | 140 | @-58 | Expense | Health
"""),
("bills", "Money", "Bill reminder", "The bills of the month on a calendar, what is late, what is due this week and how much is left to pay.", """
bill = name | amount | due_date | category | paid
bill: Rent | 1100 | @4 | Home | no
bill: Internet | 45 | @2 | Home | no
bill: Credit card | 380.4 | @-2 | Card | no
bill: Music | 11 | @9 | Subscription | no
bill: Electricity | 72.9 | @-6 | Home | yes
bill: Car tax | 210 | @20 | Tax | no
bill: Water | 38.5 | @6 | Home | no
bill: Phone | 29.9 | @12 | Home | no
bill: Movies online | 15 | @15 | Subscription | no
bill: Rent | 1100 | @-27 | Home | yes
bill: Credit card | 512 | @-32 | Card | yes
bill: Gym | 40 | @-9 | Subscription | yes
"""),
("calculator", "Money", "Loan calculator", "How much a loan really costs: the payment each month, the total and the interest, updated while you type.", ""),
("todo", "Personal", "To-do list", "Today, late and coming up. A simple list of tasks with days, and boxes to tick.", """
task = what | details | day | done
task: Water the plants |  | @0 | no
task: Call the bank | About the card | @-1 | no
task: Buy a gift for Ana | She likes tea | @2 | no
task: Book the dentist |  | @0 | yes
task: Clean the desk |  | @5 | no
task: Pay the electricity bill |  | @0 | no
task: Reply to Marcus | He asked about Saturday | @0 | no
task: Return the library books |  | @3 | no
task: Fix the kitchen lamp | Buy the bulb first | @7 | no
task: Send the photos to Mom |  | @-2 | yes
task: Water the balcony |  | @-3 | yes
"""),
("kanban", "Personal", "Kanban board", "Tasks as cards to drag from To do to Done, with priorities and deadlines.", """
task = title | details | deadline | status | priority
task: Write the home page |  | @2 | Doing | High
task: Choose the photos |  | @4 | To do | Normal
task: Fix the contact form |  | @-1 | Doing | High
task: Send the invoice |  | @1 | To do | Normal
task: Buy the domain |  | @-5 | Done | Low
task: Plan the launch party |  | @12 | To do | Low
task: Translate the site | Portuguese and Spanish | @8 | To do | High
task: Test on phones |  | @3 | Doing | Normal
task: Draw the logo |  | @-10 | Done | High
task: Pick the colors |  | @-8 | Done | Normal
"""),
("notes", "Personal", "Private notes", "A notebook with folders, search and pinned notes, kept encrypted on your own computer.", """
note = title | text | date | folder | pinned
note: Ideas for the shop | A corner with books and good light. Ask Ana about the shelves. | @-1 | Ideas | yes
note: Wi-Fi for guests | Network: Garden. The password is on the fridge. | @-12 | Personal | no
note: Meeting with Julia | She wants the menus before summer. | @-3 | Work | no
note: Gift list | Tea, a plant, the blue notebook. | @-7 | Personal | no
note: Book quotes | "The dark was only a room with the lamp off." | @-2 | Personal | yes
note: Packing for Lisbon | Comfortable shoes, the camera, a light coat. | @-5 | Personal | no
note: Name for the newsletter | Slow Mornings? The Corner? Ask the team. | @-4 | Ideas | no
note: Weekly meeting | Move it to Tuesday. Shorter, and standing up. | @-6 | Work | no
note: App for the plants | Shows who is thirsty today. | @-9 | Ideas | yes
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
habit: Drink water | Feel better | 7
  check_in: @0
  check_in: @-1
  check_in: @-2
  check_in: @-3
  check_in: @-4
  check_in: @-5
  check_in: @-6
  check_in: @-9
  check_in: @-12
  check_in: @-33
habit: Stretch | Back pain | 3
  check_in: @-1
  check_in: @-2
  check_in: @-6
  check_in: @-8
  check_in: @-15
  check_in: @-36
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
chore: Take out the trash | Anyone | Kitchen | 2
  time: @-2 | Mia
  time: @-5 | Leo
chore: Make the beds | Child | Bedroom | 1
  time: @-1 | Theo
  time: @-2 | Theo
chore: Laundry | Parent | Bathroom | 4
  time: @-1 | Mia
chore: Dust the shelves | Anyone | Living room | 14
  time: @-6 | Leo
"""),
("shopping", "Home", "Shopping list", "The list for the market, by aisle, with boxes to tick and the total so far.", """
item = name | quantity | aisle | bought | price
item: Tomatoes | 6 | Produce | no | 3.2
item: Bread | 1 | Bakery | yes | 4
item: Milk | 2 | Dairy | no | 2.8
item: Rice | 1 | Pantry | no | 5.5
item: Dish soap | 1 | Cleaning | yes | 2.1
item: Eggs | 12 | Dairy | no | 3.6
item: Bananas | 8 | Produce | yes | 1.9
item: Coffee | 1 | Pantry | no | 7.4
item: Lettuce | 1 | Produce | no | 1.5
item: Rolls | 6 | Bakery | no | 2.4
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
meal: Omelette | @0 | Breakfast | yes
meal: Roast chicken | @3 | Dinner | no
meal: Mushroom risotto | @4 | Dinner | no
meal: Green salad | @1 | Lunch | no
meal: Homemade pizza | @5 | Dinner | no
meal: Fish and rice | @-2 | Dinner | yes
meal: Vegetable curry | @-4 | Dinner | yes
grocery: Mushrooms | 300 g | no
grocery: Rice | 1 kg | yes
grocery: Eggs | 6 | yes
grocery: Flour | 1 kg | no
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
recipe: Pancakes | 20 | 4 | Let the batter rest for five minutes. | Breakfast | yes
  ingredient: Flour | 200 g
  ingredient: Eggs | 2
recipe: Mushroom risotto | 40 | 3 | Add the broth slowly and never stop stirring. | Main | no
  ingredient: Rice | 250 g
recipe: Roast potatoes | 50 | 4 | Hot oven, rosemary and patience. | Side | yes
  ingredient: Potatoes | 1 kg
recipe: Overnight oats | 5 | 1 | Make it before bed. | Breakfast | no
  ingredient: Oats | 60 g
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
plant: Orchid | Office | Medium | 8
  watering: @-3
  watering: @-11
plant: Cactus | Window | High | 25
  watering: @-14
plant: Mint | Kitchen | High | 2
  watering: @-3
plant: Peace lily | Living room | Low | 6
  watering: @-2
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
pet: Luna | 2022-02-18 | Mixed | Dog
  vaccine: Rabies | @-200 | @8 | no
pet: Mango | 2023-07-30 | Siamese | Cat
  vaccine: Triple | @-90 | @275 | no
vet_visit: Bento | @-12 | Ear infection | 85
vet_visit: Luna | @-75 | Vaccine | 40
vet_visit: Mango | @-90 | First visit | 55
"""),
("belongings", "Home", "Home inventory", "What you own, where it is, until when it has a warranty and who borrowed it.", """
belonging = name | brand | store | bought_date | warranty_date | room | price | lent_to
belonging: Laptop | Lumen | City Tech | @-400 | @20 | Office | 1190 | 
belonging: Drill | Forte | Tool Barn | @-200 | @500 | Garage | 89 | Bruno
belonging: Coffee maker | Moka | Home Shop | @-900 | @-170 | Kitchen | 130 | 
belonging: Camera | Optik | City Tech | @-100 | @630 | Bedroom | 640 | Ana
belonging: Bicycle | Vento | Wheel House | @-320 | @45 | Garage | 520 | 
belonging: Sofa | Nube | Home Shop | @-610 | @120 | Living room | 980 | 
belonging: Tent | Trail | Outdoor Co | @-150 | @580 | Garage | 210 | Clara
belonging: Headphones | Optik | City Tech | @-60 | @670 | Office | 180 | 
"""),
("books", "Personal", "Reading list", "Books to read, being read and finished, with your rating and the quotes you want to keep.", """
book = title | author | pages | finished_date | status | rating
quote = text | page
book: The Night Garden | L. Moreau | 320 | @-20 | Finished | 9
  quote: The dark was only a room with the lamp off. | 112
book: Small Machines | T. Okafor | 210 |  | Reading | 
book: Salt and Paper | I. Lind | 280 |  | Want to read | 
book: A Year of Bread | M. Rossi | 190 | @-70 | Finished | 7
book: The Lighthouse Letters | P. Adeyemi | 264 | @-45 | Finished | 8
  quote: Every storm arrives with its own mail. | 31
book: Maps for Walking | T. Okafor | 156 | @-110 | Finished | 9
book: How Rivers Think | C. Duarte | 240 |  | Reading | 
book: The Quiet Kitchen | M. Rossi | 198 |  | Want to read | 
book: Blue Hour | L. Moreau | 344 |  | Want to read | 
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
subject: History | Mr. Amari
  exam: Revolutions | @-9 | 9
  session: Reading | @-3 | 2.5
subject: Chemistry | Ms. Vale
  exam: Bonds | @-6 | 6.5
  exam: Solutions | @11 | 
  session: Exercises | @-4 | 1
homework: Essay on cities | @5 | History | no
homework: Lab notes | @-4 | Chemistry | yes
homework: Read chapter 6 | @1 | Biology | no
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
workout: Legs | @-8 | 50 | Strength
  exercise: Squat | 4 | 8 | 55
  exercise: Leg press | 3 | 12 | 90
workout: Long run | @-12 | 58 | Running
workout: Back and arms | @-2 | 45 | Strength
  exercise: Deadlift | 4 | 6 | 80
  exercise: Rowing | 3 | 10 | 40
workout: Upper body | @-33 | 48 | Strength
  exercise: Bench press | 4 | 8 | 40
workout: Yoga | @-38 | 40 | Yoga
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
symptom: Allergy | @-6 | 08:15 | Dust | 5
symptom: Headache | @-14 | 16:00 | Little sleep | 5
symptom: Sore throat | @-18 | 07:40 | Cold weather | 3
symptom: Back pain | @-24 | 20:10 | Long day sitting | 6
medicine: Allergy pill | 1 pill | Night | @14
medicine: Eye drops | 2 drops | Morning and night | @5
visit: Dr. Lane | @-30 | Allergy
visit: Dr. Osei | @34 | Eye exam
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
trip: Paraty | @-60 | @-55 | 900 | Done
  expense: Bus | 80 | @-60 | Transport
  expense: Boat tour | 65 | @-58 | Tours
  expense: Restaurants | 190 | @-57 | Food
packing_item: Comfortable shoes | 1 | no
packing_item: Sunscreen | 1 | no
packing_item: Passport | 1 | yes
plan: Oceanarium | @23 | 11:00 | Parque das Nações
plan: Sunset at the castle | @24 | 18:30 | Castelo de S. Jorge
"""),
("launch", "Landing pages", "Product launch page", "A dark page for a product that is coming: a glowing headline, a waiting list kept in Firebase, plans with a yearly discount and questions that open.", ""),
("cafe", "Landing pages", "Café website", "A warm page for a place on the corner, with a drawn cup of coffee, a menu in tabs, the address and the hours.", ""),
("portfolio", "Landing pages", "Designer portfolio", "Huge type, projects in a colorful grid that filters by kind of work, and a second page about the person.", ""),
("landing", "Landing pages", "Studio page", "A page with a layout of its own: a colorful header, a grid of numbers, plans with a yearly discount and questions that open.", ""),
("gallery", "Design", "Media library", "Photos, videos and music kept inside the encrypted data, in albums. Add a picture and see it in the grid.", """
photo = caption | picture | taken | album
clip = name | film | notes
song = name | artist | sound
photo: Sunset at the bay | @file:hero.svg | @-3 | Trips
photo: The arches at night | @file:arches.svg | @-5 | Trips
photo: Houses on the hill | @file:houses.svg | @-6 | Trips
photo: A morning at the beach | @file:beach.svg | @-20 | Family
photo: The colorful steps | @file:steps.svg | @-22 | Family
photo: Sailing alone | @file:lost.svg | @-41 | Work
clip: The bay at the end of the day | @file:bay.webm | Boats, birds and the cable car
clip: Kites over the hill | @file:kites.webm | A windy Sunday
song: Slow Morning | Aurora | @file:morning.mp3
song: By the Sea | Aurora | @file:sea.mp3
"""),
("hello", "First steps", "Hello World", "The smallest app there is: one screen and one text.", ""),
("weather", "Online services", "Weather", "Looks for a city and shows the weather of the next days, asking a free service on the internet.", ""),
("assistant", "Online services", "Chat with Claude", "A chat with Claude that keeps the conversations on your computer. It asks for your own key when it is installed.", """
chat = title
message = role | content
chat: Dinner with what I have
  message: user | I have eggs, tomatoes and old bread. What can I cook?
  message: assistant | Shakshuka with toast. Cook the tomatoes with garlic until they are thick, open the eggs on top, cover for five minutes, and toast the bread to go with it.
chat: A name for my café
  message: user | Give me three short names for a café on a corner.
  message: assistant | 1. Aurora: it opens early. 2. The Corner: people already call it that. 3. Second Cup: nobody stops at one.
chat: Explain compound interest
  message: user | Explain compound interest in two sentences.
  message: assistant | You earn interest on your money, and then interest on that interest. That is why time matters more than the amount: 100 a month for 30 years beats 200 a month for 12.
"""),
("whatsapp", "Online services", "WhatsApp desk", "Receives and answers messages of the WhatsApp Business service, checking that each one is genuine.", """
contact = name | phone
message = text | direction | seen
contact: Ana Costa | 15550110
  message: Hi! Do you make cakes for Saturday? | received | yes
  message: We do! For how many people? | sent | yes
  message: About twenty. Chocolate, please. | received | yes
  message: Done. It will be ready at 10. | sent | yes
  message: Hi, is the cake ready? | received | no
contact: Bruno Dias | 15550121
  message: Can I pick it up tomorrow? | received | yes
  message: See you tomorrow! | sent | yes
contact: Clara Nunes | 15550133
  message: The cupcakes were a success. Thank you! | received | no
contact: Hugo Martin | 15550183
  message: How much is the lemon tart? | received | yes
  message: It is 26. Would you like one? | sent | yes
"""),
("facebook", "Online services", "Page posts", "Writes drafts and publishes them on a Facebook page.", """
draft = message | link | posted
draft: We open on Saturday at 9. Come for coffee! |  | no
draft: Thank you for the first hundred visits. |  | yes
draft: New on the menu: carrot cake, only on Fridays. |  | no
draft: We are looking for someone to join the morning team. Write to us! | https://aurora.example/jobs | no
"""),
("api", "Online services", "Tasks API", "An app that answers other programs on your computer: it lists, creates, changes and deletes tasks over HTTP.", """
task = title | due_date | done
task: Renew the certificate | @5 | no
task: Clean the logs | @-1 | no
task: Update the docs | @-3 | yes
task: Call the bank | @1 | no
task: Send the report | @0 | no
task: Back up the server | @3 | no
task: Order new keyboards | @-6 | yes
"""),
]
# These use a service or a key. On the site, a pretend one answers most of them.
LIMITED = {
    "firebase": "In this demo a pretend service answers. To use it for real, put your Firebase project in the code.",
    "launch": "Joining the list needs your own Firebase project. Everything else works right here.",
    "assistant": "In this demo the answers are ready-made. To talk to Claude, install rio and use your own key.",
    "whatsapp": "In this demo nothing is really sent. To talk to WhatsApp, install rio and use your own keys.",
    "facebook": "In this demo nothing is really published. To use your page, install rio and use your own key.",
    "weather": "The first forecast here is an example. Search for a city and the answer comes from the real service.",
    "api": "Here you can see the screen. Answering other programs needs the installed rio.",
}
# The examples that open with the pretend services of demo.js, and what each does when it opens.
DEMO = {
    "team": ["sign_in(first(member))"],
    "firebase": ['sign_in("ana@example.com", "demo1234")', "load()"],
    "launch": [],
    "assistant": ["choose(first(chat))"],
    "whatsapp": ["choose(first(contact))"],
    "facebook": ["refresh()"],
    "weather": ["look()"],
    "api": [],
}

# (name, group, title, one line, what to know, table of options, sample, code, least height)
COMPONENTS = [
("table", "Records", "Table", "Records in rows, with a button to add, and a form that opens when a row is clicked.",
 "Name the list, and inside the table say what to `show`. The first field is the title of the row. Boxes can be ticked right in the row, and calculations work like any field.",
 [("`table: client`", "Every field"), ("`show: name stage`", "Only these fields, in this order"), ("`… where stage is \"Won\"`", "Only some records"), ("`sort: value down`", "The order. `down` starts from the greatest"), ("`search: name phone`", "A search box for those fields"), ("`highlight: late`", "Marks the records where a calculation is true"), ("`click: choose`", "Runs an action with the record instead of opening its form")],
 """
client = name | phone | value | stage | since_date
client: Ana Costa | 555-0110 | 1200 | Talking | @-12
client: Bruno Dias | 555-0121 | 800 | Lead | @-3
client: Clara Nunes | 555-0133 | 3500 | Won | @-40
client: Diego Alves | 555-0148 | 2100 | Lead | @-1
""", '''app "Clients"
  currency: USD

memory
  list client
    name
    phone
    since_date
    value: money
    stage: "Lead" "Talking" "Won"

display
  screen "Clients"
    table: client
      show: name phone value stage
      search: name
      sort: value down
''', 260),
("board", "Records", "Board", "Columns of cards to drag between, like a kanban or a sales pipeline.",
 "The field after `by` has to be a choice, and each option becomes a column. Dragging a card changes the record.",
 [("`board: task by status`", "One column for each option of `status`"), ("`show: title value`", "What each card shows. The first one is the title"), ("`… where stage is not \"Lost\"`", "Leaves some records out"), ("`sort: due_date`", "The order of the cards")],
 """
client = name | phone | value | stage | since_date
client: Ana Costa | 555-0110 | 1200 | Talking | @-12
client: Bruno Dias | 555-0121 | 800 | Lead | @-3
client: Clara Nunes | 555-0133 | 3500 | Won | @-40
client: Diego Alves | 555-0148 | 2100 | Lead | @-1
""", '''app "Clients"
  currency: USD

memory
  list client
    name
    phone
    since_date
    value: money
    stage: "Lead" "Talking" "Won"

display
  screen "Pipeline"
    board: client by stage
      show: name value
''', 320),
("cards", "Records", "Cards", "The same records as a table, as cards in a grid.",
 "Good for notes, recipes and anything with a longer text. It takes the same lines as a table.",
 [("`show: title text`", "What each card shows"), ("`search: title`", "A search box"), ("`sort: date down`", "The order"), ("`highlight: pinned`", "Marks some of the cards"), ("`click: choose`", "Runs an action with the record")],
 """
note = title | text | date
note: Ideas for the shop | A corner with books and good light. | @-1
note: Guests on Friday | Buy bread, cheese and olives. | @-3
note: Meeting with Julia | She wants the menus before summer. | @-5
""", '''app "Notes"

memory
  list note
    title
    text
    date

display
  screen "Notes"
    cards: note
      show: title text
      search: title text
      sort: date down
''', 240),
("calendar", "Records", "Calendar", "A month, with each record on its day.",
 "The field after `by` has to be a date. Clicking a day adds a record on it, and clicking a record opens it.",
 [("`calendar: bill by due_date`", "Each bill on the day it is due"), ("`show: name amount`", "What is written on the day"), ("`… where not paid`", "Only some records")],
 """
bill = name | amount | due_date
bill: Rent | 1100 | @2
bill: Internet | 45 | @5
bill: Card | 380 | @-4
""", '''app "Bills"
  currency: USD

memory
  list bill
    name
    amount
    due_date

display
  screen "Calendar"
    calendar: bill by due_date
      show: name amount
''', 420),
("form", "Records", "Form", "The form to add or change a record, placed anywhere on the screen.",
 "Tables, boards, cards and calendars already open the right form. Use this one when the form should be part of the screen. The fields come from the list, each with the right control.",
 [("`form: client`", "A form to add a client"), ("`form: chosen`", "A form to change the chosen record"), ("`open new client(name: \"Ana\")`", "Inside an action: opens the form in a window, already filled")],
 "", '''app "Guest book"

memory
  list guest
    name
    email
    message_text
    coming: "Yes" "No" "Maybe"

display
  screen "Welcome"
    form: guest
    table: guest
      show: name coming
''', 420),
("number", "Numbers", "Number", "A value in large type, for what matters most on the screen.",
 "Give it a title and any calculation, or the name of a `total`. When the app has a `currency`, money looks like money.",
 [("`number: forecast`", "Shows a `total`, with its name as the title"), ("`number: \"Open\" count(task where not done)`", "A title and a calculation"), ("`sum`, `count`, `average`, `min`, `max`", "What can be calculated over many records")],
 """
client = name | phone | value | stage | since_date
client: Ana Costa | 555-0110 | 1200 | Talking | @-12
client: Bruno Dias | 555-0121 | 800 | Lead | @-3
client: Clara Nunes | 555-0133 | 3500 | Won | @-40
client: Diego Alves | 555-0148 | 2100 | Lead | @-1
""", '''app "Clients"
  currency: USD

memory
  list client
    name
    phone
    since_date
    value: money
    stage: "Lead" "Talking" "Won"

  total forecast = sum(client.value where stage is not "Won")

display
  screen "Summary"
    row
      number: forecast
      number: "Clients" count(client)
      number: "Average sale" money(average(client.value))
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

memory
  list entry
    what
    amount
    category: "Food" "Home" "Transport" "Fun"

display
  screen "Where it goes"
    chart: sum(entry.amount) by category
''', 230),
("text", "Text and media", "Text", "Titles, subtitles and texts, fixed or calculated.",
 "Join texts, numbers and dates with `+`. The size, the color and everything else go in `design`.",
 [("`title: \"Hi\"`", "The largest one"), ("`subtitle: \"Today\"`", "A smaller title"), ("`text: \"Total: \" + money(x)`", "Any calculation"), ("`text: note as muted`", "Looks like the name `muted` of `design`"), ("`markdown: value`", "Headings, lists, tables and links, in Markdown"), ("`code: value`", "Fixed width, exactly as it is. Lists are shown as JSON")],
 "", '''app "Texts"

memory
  temporary cups = 3

display
  screen "Texts"
    title: "Good morning"
    subtitle: "Your day so far"
    text: "You had " + cups + " cups of coffee."
    text: "That is " + cups * 80 + " mg of caffeine." as muted
    code: {cups: cups, last: "10:40"}

design
  muted
    color: muted
''', 230),
("image", "Text and media", "Image, video and audio", "Pictures, videos and sounds: from the data, from a file or from the internet.",
 "A field named `photo`, `picture`, `video` or `audio` keeps the file inside the encrypted data. Choose a picture from your computer to try it. Here it never leaves this page.",
 [("`image: p.photo`", "A field of a record"), ("`image: \"logo.png\"`", "A file next to the app"), ("`image: \"https://…\"`", "An address, listed in `connects`"), ("`video: c.film`, `audio: s.sound`", "The same, with controls to play")],
 "", '''app "Pictures"

memory
  temporary picture = empty

display
  screen "Pictures"
    upload: picture
    if picture
      image: picture as photo
    else
      text: "Choose a picture to see it here." as muted

design
  photo
    max_height: 260
    round: 12

  muted
    color: muted
''', 150),
("link", "Text and media", "Link", "Opens an address, or another screen of the app.",
 "When the text after `to` is the name of a screen, the link goes to it. Otherwise it is an address.",
 [("`link: \"Help\" to \"Help\"`", "Goes to the screen named Help"), ("`link: \"Site\" to \"https://example.com\"`", "Opens the browser"), ("`link: \"Write\" to \"mailto:me@example.com\"`", "Opens the email program"), ("`go \"Help\"`", "The same as a step, inside an action")],
 "", '''app "Links"

display
  screen "Home"
    text: "Nothing here yet."
    link: "Read the help" to "Help"

  screen "Help"
    text: "You found it."
    link: "Go back" to "Home"
''', 160),
("button", "Controls", "Button", "Does something when it is clicked.",
 "A single step goes after `do`. More than one goes indented under the button, or in an `action` with a name.",
 [("`button: \"Save\" do save()`", "Runs an action"), ("`button: \"More\" do cups += 1`", "Runs one step"), ("`button: \"Delete\" as danger_button`", "Another look, from `design`"), ("`box do choose(c)`", "Any part can be clicked, not only buttons")],
 "", '''app "Counter"

memory
  temporary cups = 0

display
  screen "Counter"
    number: "Cups today" cups
    row
      button: "One more" do cups += 1
      button: "Start over" as plain
        cups = 0
        show "A fresh start"

design
  plain
    background: panel
    color: ink
    border: 1px solid line
''', 170),
("field", "Controls", "Field", "Fields to type in. What is typed goes to a temporary value, and the screen follows.",
 "`field` has one line and `long field` has many. With `do`, a field runs something when Enter is pressed.",
 [("`field: search \"Search\"`", "Fills `search`. The text is the hint"), ("`field: city \"City\" do look()`", "Runs an action with Enter"), ("`long field: draft \"Message\"`", "Many lines"), ("`temporary amount = 0`", "A value that starts as a number stays a number")],
 "", '''app "Tip"
  currency: USD

memory
  temporary bill = 80
  temporary people = 2

display
  screen "Split the bill"
    grid: 2
      column
        text: "Bill" as muted
        field: bill
      column
        text: "People" as muted
        field: people
    number: "Each one pays, with 10% tip" money(bill * 1.1 / max(people, 1))

design
  muted
    color: muted
''', 200),
("checkbox", "Controls", "Checkbox", "A box that turns something on or off.",
 "The value becomes `yes` or `no`, ready to use in `if` and in filters. For a box saved in a record, write `yes or no` in the field.",
 [("`checkbox: only_open \"Only open\"`", "Changes the value `only_open`"), ("`checkbox: dark \"Dark\" do save()`", "Also runs something when it changes"), ("`done: yes or no`", "In a `list`: a box kept in each record")],
 """
task = title | done
task: Water the plants | no
task: Book the dentist | yes
task: Call Ana | no
""", '''app "Tasks"

memory
  list task
    title
    done: yes or no

  temporary only_open = yes

display
  screen "Tasks"
    checkbox: only_open "Only what is left"
    table: task where not only_open or not done
      show: title done
''', 240),
("choice", "Controls", "Choice", "A choice from a list, or from your records.",
 "The options come from a list written there, or from the records you keep.",
 [("`choice: city from [\"rio\", \"Lisbon\"]`", "A list"), ("`choice: chosen from client`", "One of the records. The value holds the whole record"), ("`choice: plan from plans() do update()`", "Runs something when it changes")],
 """
client = name | phone | value | stage | since_date
client: Ana Costa | 555-0110 | 1200 | Talking | @-12
client: Bruno Dias | 555-0121 | 800 | Lead | @-3
client: Clara Nunes | 555-0133 | 3500 | Won | @-40
client: Diego Alves | 555-0148 | 2100 | Lead | @-1
""", '''app "Clients"
  currency: USD

memory
  list client
    name
    phone
    since_date
    value: money
    stage: "Lead" "Talking" "Won"

  temporary chosen = empty

display
  screen "Look up"
    choice: chosen from client
    if chosen
      box
        subtitle: chosen.name
        text: chosen.phone + " · " + chosen.stage
        text: money(chosen.value) as strong

design
  strong
    weight: 700
''', 220),
("upload", "Controls", "Upload", "Lets the person choose a file.",
 "The value gets the file. Inside an action, `read_file(file)` gives its text, and `parse_csv` turns a spreadsheet into a list.",
 [("`upload: document`", "Fills the value `document`"), ("`read_file(document)`", "The text of the file"), ("`parse_csv(read_file(document))`", "A list with one item for each row"), ("`upload: document do import()`", "Runs an action once it is chosen")],
 "", '''app "Reader"

memory
  temporary document = empty
  temporary content = ""

display
  screen "Reader"
    text: "Choose a text file from your computer."
    upload: document do load()
    if content
      code: content

logic
  action load()
    content = slice(read_file(document), 0, 400)
''', 150),
("row", "Layout", "Row, column and box", "Put parts side by side, stacked, or inside a card.",
 "Parts go indented under them, one inside another as much as you like. `space` pushes what comes after it to the end, and `divider` draws a line.",
 [("`row`", "Side by side"), ("`column`", "Stacked"), ("`box`", "A card"), ("`row as apart`", "How they line up goes in `design`, with `justify`, `align` and any other setting of CSS"), ("`space`, `divider`", "An empty space, and a line")],
 "", '''app "Layout"

display
  screen "Order"
    box
      row as middle
        subtitle: "Order 1042"
        space
        text: "Paid" as tag
      divider
      row
        column
          text: "2 × Coffee"
          text: "1 × Cake"
        space
        text: "$14.50" as strong

design
  middle
    align: center

  tag
    background: highlight
    space_inside: 2 10
    round: 20

  strong
    weight: 700
''', 210),
("grid", "Layout", "Grid", "Columns of the same size, or of the sizes you want.",
 "`grid: 3` makes three columns. For anything else, a name of `design` with `columns` takes what CSS grid takes, and `phone` changes it in narrow windows.",
 [("`grid: 3`", "Three equal columns"), ("`columns: \"2fr 1fr\"`", "In `design`: one column twice as wide"), ("`columns: \"repeat(auto-fill, minmax(200px, 1fr))\"`", "As many as fit"), ("`phone`, with `columns: \"1fr\"` inside", "In a narrow window"), ("`grid_column: span 2`", "In the design of a part: takes two columns")],
 "", '''app "Grid"

display
  screen "Grid"
    grid as uneven
      box as filled
        subtitle: "Wide"
      box
        text: "One"
      box
        text: "Two"
      box as whole
        text: "The whole width"

design
  uneven
    columns: "2fr 1fr 1fr"
    gap: 12

  filled
    background: accent
    color: white

  whole
    grid_column: span 3
''', 200),
("popup", "Layout", "Popup", "A window over the screen, open while a value is true.",
 "Put any part inside. Closing it turns the value off by itself.",
 [("`popup: adding \"New client\"`", "Open while `adding` is true"), ("`popup: chosen, chosen.name`", "Open while there is a chosen record"), ("`adding = no`", "As a step: closes it")],
 "", '''app "Dialog"

memory
  temporary open_it = no
  temporary answer = "Nothing yet"

display
  screen "Dialog"
    button: "Ask me" do open_it = yes
    text: answer as muted
    popup: open_it "Coffee or tea?"
      text: "Choose with care."
      row
        button: "Coffee"
          answer = "Coffee it is"
          open_it = no
        button: "Tea"
          answer = "Tea it is"
          open_it = no

design
  muted
    color: muted
''', 300),
("screen", "Layout", "Screens and tabs", "Each screen is a tab. Hidden ones open from a link or an action.",
 "An app can have as many screens as it needs. The tabs can sit at the top, on the side, or be hidden.",
 [("`screen \"Clients\"`", "A tab"), ("`screen \"Details\" hidden`", "No tab. Opened with `go`"), ("`go \"Details\"`", "Opens a screen, inside an action"), ("`tabs: side`", "In the `app` of `design`: `top`, `side` or `hidden`"), ("`screen \"Home\" as narrow`", "A look for the whole screen")],
 "", '''app "Tabs"

display
  screen "Today"
    title: "Today"
    text: "Three things to do."

  screen "Week"
    title: "Week"
    text: "A quiet one."

  screen "About"
    title: "About"

design
  app
    tabs: side
''', 200),
("if", "Logic", "If", "Shows parts only in some cases.",
 "Works with temporary values, records and any calculation. In a single value, use `if … then … else`.",
 [("`if chosen`", "When it isn't empty, zero or no"), ("`else if`, `else`", "The other cases"), ("`text: if late then \"Late\" else \"On time\"`", "Inside a value"), ("`and`, `or`, `not`, `in`", "Combine conditions")],
 "", '''app "Water"

memory
  temporary glasses = 5

display
  screen "Water"
    number: "Glasses" glasses
    row
      button: "Drink" do glasses += 1
      button: "Reset" do glasses = 0
    if glasses >= 8
      text: "Well done. That is enough for today." as cheer
    else if glasses >= 4
      text: "Halfway there."
    else
      text: "Your plants drank more than you."

design
  cheer
    color: accent
    weight: 600
''', 200),
("for-each", "Logic", "For each", "Repeats parts for each record or each item of a list.",
 "Use it when a table or cards aren't what you want and you need a layout of your own.",
 [("`for each c in client`", "Each record"), ("`for each c in client where stage is \"Won\" sort name limit 5`", "Only some, in order"), ("`for each n in range(5)`", "From 1 to 5"), ("`for each i in [\"a\", \"b\"]`", "Each item of a list")],
 """
client = name | phone | value | stage | since_date
client: Ana Costa | 555-0110 | 1200 | Talking | @-12
client: Bruno Dias | 555-0121 | 800 | Lead | @-3
client: Clara Nunes | 555-0133 | 3500 | Won | @-40
client: Diego Alves | 555-0148 | 2100 | Lead | @-1
""", '''app "Clients"
  currency: USD

memory
  list client
    name
    phone
    since_date
    value: money
    stage: "Lead" "Talking" "Won"

display
  screen "Best clients"
    for each c in client sort value down limit 3
      box
        row as middle
          column as close
            text: c.name as strong
            text: c.stage as fine
          space
          text: money(c.value) as large

design
  middle
    align: center

  close
    gap: 0

  strong
    weight: 600

  fine
    color: muted
    size: 13

  large
    size: 20
''', 260),
("action", "Logic", "Action", "Steps that change something: records, values, or what is on the screen.",
 "Give it a name and what it needs. `stop` ends it with a message, and `show` tells that it worked.",
 [("`action sell(item, quantity)`", "A name and what it gets"), ("`item.stock -= quantity`", "Changes a record"), ("`add sale(product: item)`", "Creates a record"), ("`delete item`", "Deletes a record"), ("`stop \"Only 2 left.\"`", "Ends, and shows why"), ("`every 10 minutes`", "Steps that run by themselves, in the installed rio")],
 """
product = name | price | stock
product: Coffee beans | 19 | 2
product: Gift mug | 14 | 5
""", '''app "Shop"
  currency: USD

memory
  list product
    name
    price
    stock

display
  screen "Shop"
    for each p in product
      row as middle
        text: p.name + ", " + money(p.price)
        text: p.stock + " left" as muted
        space
        button: "Sell" do sell(p)

logic
  action sell(p)
    if p.stock < 1
      stop "No more " + p.name + "."
    p.stock -= 1
    show "Sold one " + p.name

design
  middle
    align: center

  muted
    color: muted
''', 190),
("design", "Looks", "Design", "A name for a look, to use in many places.",
 "The screens say what there is, and `design` says how it looks. A setting is any CSS property, with `_` in place of `-`.",
 [("`box as card`", "Looks like `card`"), ("`box as card chosen if c is picked`", "A second name, only in some cases"), ("`button`", "In `design`, the name of a part changes all of them"), ("`hover`, `focus`, `active`", "Inside a name: when the mouse is over, and so on"), ("`dark`", "Inside a name: only in the dark look"), ("`phone`", "Inside a name: only in narrow windows")],
 "", '''app "Styles"

display
  screen "Styles"
    grid: 2
      box as card
        text: "New" as badge corner
        subtitle: "Point here"
      box as card
        subtitle: "And here"

design
  card
    space_inside: 22
    round: 16
    background: "linear-gradient(135deg, #3a3f86, #6d74d8)"
    color: white
    transition: "opacity .2s"
    hover
      opacity: 0.85

  badge
    background: #f4bd57
    color: #23265c
    space_inside: 2 10
    round: 20
    size: 12
    weight: 700

  corner
    align: center
    width: 52
''', 190),
("colors", "Looks", "Colors and font", "The colors, the font and the shape of the whole app.",
 "They go in the `app` of `design`. Change a few settings and every part follows. The app keeps a light and a dark look unless you allow only one.",
 [("`accent`, `background`, `panel`, `text`, `line`", "Colors"), ("`button`, `button_text`", "The main button"), ("`font`, `size`", "Letters"), ("`round`", "How round the corners are"), ("`width`", "The most the content can be wide"), ("`mode: dark`", "Only the dark look"), ("`tabs: side`", "Where the tabs go")],
 """
client = name | phone | value | stage | since_date
client: Ana Costa | 555-0110 | 1200 | Talking | @-12
client: Bruno Dias | 555-0121 | 800 | Lead | @-3
client: Clara Nunes | 555-0133 | 3500 | Won | @-40
client: Diego Alves | 555-0148 | 2100 | Lead | @-1
""", '''app "Midnight"
  currency: USD

memory
  list client
    name
    phone
    since_date
    value: money
    stage: "Lead" "Talking" "Won"

display
  screen "Clients"
    number: "All together" money(sum(client.value))
    table: client
      show: name stage value

design
  app
    mode: dark
    background: #14162e
    panel: #1f2247
    line: #34386b
    text: #f3efe6
    accent: #f4bd57
    button: #f4bd57
    button_text: #14162e
    round: 14
    font: "Georgia, serif"
''', 300),
]
