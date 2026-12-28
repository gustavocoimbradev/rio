"""The course: one app that grows in ten lessons, the till of a beach kiosk.

Every text is written three times: English, Portuguese and Spanish. The code is written in English, and
NAMES and TEXTS say how each name and each text in quotes is written in the other two languages.
"""
import re

NAMES = {
    "product": ("produto", "producto"), "name": ("nome", "nombre"), "price": ("preço", "precio"), "stock": ("estoque", "existencias"),
    "kind": ("tipo", "tipo"), "Drink": ("Bebida", "Bebida"), "Food": ("Comida", "Comida"), "Dessert": ("Sobremesa", "Postre"),
    "cold": ("gelado", "frío"), "worth": ("vale", "vale"), "low": ("acabando", "por_acabar"), "order": ("pedido", "pedido"),
    "customer": ("cliente", "cliente"), "quantity": ("quantidade", "cantidad"), "stage": ("etapa", "etapa"), "Waiting": ("Esperando", "Esperando"),
    "Ready": ("Pronto", "Listo"), "Delivered": ("Entregue", "Entregado"), "bill": ("conta", "cuenta"), "only_waiting": ("só_esperando", "solo_esperando"),
    "sell": ("vender", "vender"), "USD": ("BRL", "USD"), "card": ("cartão", "tarjeta"),
}
TEXTS = {
    "My kiosk": ("Meu quiosque", "Mi quiosco"), "Home": ("Início", "Inicio"), "Hello, beach!": ("Olá, praia!", "¡Hola, playa!"),
    "Hello, Rio!": ("Olá, Rio!", "¡Hola, Río!"), "Open every day of sun.": ("Aberto todo dia de sol.", "Abierto todos los días de sol."),
    "Products": ("Produtos", "Productos"), "Orders": ("Pedidos", "Pedidos"), "Counter": ("Balcão", "Mostrador"), "Summary": ("Resumo", "Resumen"),
    "In stock": ("Em estoque", "En existencias"), "To receive": ("A receber", "Por cobrar"), "Only waiting": ("Só quem espera", "Solo quien espera"),
    "Call the customer!": ("Chame o cliente!", "¡Llama al cliente!"), "Sell one": ("Vender um", "Vender uno"), "Sold: ": ("Vendido: ", "Vendido: "),
    "Sold out!": ("Acabou!", "¡Se acabó!"), " left": (" restantes", " restantes"), ", ": (", ", ", "),
    # What the kiosk sells, and to whom.
    "Coconut water": ("Água de coco", "Agua de coco"), "Iced tea": ("Mate gelado", "Té helado"), "Corn on the cob": ("Milho cozido", "Elote"),
    "Grilled cheese": ("Queijo coalho", "Queso asado"), "Lime juice": ("Limonada", "Limonada"),
}


def local(code, tongue):
    """The code in the language of the page."""
    if not tongue:
        return code

    def word(m):
        w = m[0]
        if w[0] == '"':
            return w if w == '""' or w[1:-1].startswith("#") else f'"{(TEXTS.get(w[1:-1]) or NAMES[w[1:-1]])[tongue - 1]}"'
        return NAMES[w][tongue - 1] if w in NAMES else w
    return re.sub(r'"[^"\n]*"|\w+', word, code)


GOODS = """
product = name | price | stock | kind
product: "Coconut water" | 8 | 24 | Drink
product: "Iced tea" | 6 | 3 | Drink
product: "Corn on the cob" | 10 | 12 | Food
product: "Grilled cheese" | 12 | 1 | Food
"""
ORDERS = GOODS + """
order = customer | product | quantity | stage
order: Ana | 1 | 2 | Waiting
order: Bruno | 3 | 1 | Waiting
order: Clara | 4 | 3 | Ready
"""

# Each lesson: its address, drawing, title, what it teaches in a line, a few words to begin, the pieces of code it
# presents, the code it starts with, the same code after everything was done, the sample records and what to do.
#
# What to do is a text, a hint and how the page knows it was done: a pattern to find in the code, where <name> is a
# name of the code, or what the person did in the app: "add", "edit <field>", "check" or "press".
LESSONS = [
dict(slug="hello", art="sun", title=("Your first app", "Seu primeiro app", "Tu primera app"),
    about=("Write four lines and see an app come alive.", "Escreva quatro linhas e veja um app ganhar vida.", "Escribe cuatro líneas y mira cómo cobra vida una app."),
    text=("Welcome to the beach! In this course you make the till of a kiosk, one small step at a time. On one side is the code. On the other, the app it makes. **Change the code and the app changes with it.**",
          "Boas-vindas à praia! Neste curso você faz o caixa de um quiosque, um passo pequeno por vez. De um lado está o código. Do outro, o app que ele faz. **Mude o código e o app muda junto.**",
          "¡Te damos la bienvenida a la playa! En este curso haces la caja de un quiosco, paso a paso. De un lado está el código. Del otro, la app que hace. **Cambia el código y la app cambia con él.**"),
    pieces=[('app "My kiosk"', ("The name of your app", "O nome do seu app", "El nombre de tu app")),
            ("display", ("Where the screens go", "Onde ficam as telas", "Donde van las pantallas")),
            ('  screen "Home"', ("A screen. Each one becomes a tab", "Uma tela. Cada uma vira uma aba", "Una pantalla. Cada una es una pestaña")),
            ('    title: "Hello, beach!"', ("What is on the screen. What belongs to a line has two more spaces than it", "O que aparece na tela. O que faz parte de uma linha tem dois espaços a mais que ela", "Lo que hay en la pantalla. Lo que es parte de una línea tiene dos espacios más que ella"))],
    start="""app "My kiosk"

display
  screen "Home"
    title: "Hello, beach!"
""",
    answer="""app "My kiosk"

display
  screen "Home"
    title: "Hello, Rio!"
    text: "Open every day of sun."
""",
    seed="",
    goals=[(("Change what the title says", "Mude o que o título diz", "Cambia lo que dice el título"), '    title: "Hello, Rio!"', r'^    title: "(?!<Hello, beach!>")[^"\n]+"'),
           (("Add a line with a text under the title", "Adicione uma linha com um texto embaixo do título", "Agrega una línea con un texto debajo del título"), '    text: "Open every day of sun."', r'^    text: "[^"\n]+"')]),

dict(slug="data", art="list", title=("What you keep", "O que você guarda", "Lo que guardas"),
    about=("Say what the app should remember, and get the form and the table.", "Diga o que o app deve lembrar e ganhe o formulário e a tabela.", "Di qué debe recordar la app y obtén el formulario y la tabla."),
    text=("A kiosk needs a list of products. With a `list`, inside `memory`, you say what each one has, and rio makes the rest: the table, the button to add and the form.",
          "Um quiosque precisa de uma lista de produtos. Com uma `list`, dentro de `memory`, você diz o que cada um tem, e o rio faz o resto: a tabela, o botão de adicionar e o formulário.",
          "Un quiosco necesita una lista de productos. Con una `list`, dentro de `memory`, dices qué tiene cada uno, y rio hace el resto: la tabla, el botón de agregar y el formulario."),
    pieces=[("memory", ("What the app remembers", "O que o app lembra", "Lo que la app recuerda")),
            ("  list product", ("A list of things to keep, one field in each line", "Uma lista de coisas para guardar, um campo em cada linha", "Una lista de cosas para guardar, un campo en cada línea")),
            ("    price: money", ("One piece of information about it. This one is money", "Uma informação sobre ela. Esta é dinheiro", "Un dato sobre ella. Este es dinero")),
            ("    table: product", ("Shows all of them in a table", "Mostra todos em uma tabela", "Los muestra todos en una tabla"))],
    start="""app "My kiosk"
  currency: USD

memory
  list product
    name
    price: money

display
  screen "Products"
    table: product
""",
    answer="""app "My kiosk"
  currency: USD

memory
  list product
    name
    price: money
    stock: number

display
  screen "Products"
    table: product
""",
    seed='product = name | price\nproduct: "Coconut water" | 8\nproduct: "Iced tea" | 6\nproduct: "Corn on the cob" | 10',
    goals=[(("Make each product also keep how many there are", "Faça cada produto guardar também quantos tem", "Haz que cada producto guarde también cuántos hay"), "    stock: number", r"^  list <product>\n(?:    .*\n)*?    [^\W\d]\w*: number"),
           (("In the app, press the button to add and create a product", "No app, aperte o botão de adicionar e crie um produto", "En la app, pulsa el botón de agregar y crea un producto"), "", "add")]),

dict(slug="choices", art="coconut", title=("Choices and boxes", "Escolhas e caixinhas", "Opciones y casillas"),
    about=("Fields to choose from a list, and boxes to tick.", "Campos para escolher de uma lista e caixinhas para marcar.", "Campos para elegir de una lista y casillas para marcar."),
    text=("When a field only has a few answers, write them after the name, each one in quotes. With `yes or no`, it becomes a box to tick.",
          "Quando um campo só tem algumas respostas, escreva todas depois do nome, cada uma entre aspas. Com `yes or no`, ele vira uma caixinha de marcar.",
          "Cuando un campo solo tiene unas pocas respuestas, escríbelas después del nombre, cada una entre comillas. Con `yes or no`, se vuelve una casilla para marcar."),
    pieces=[('    kind: "Drink" "Food"', ("A choice. The first one is used when nobody chooses", "Uma escolha. A primeira vale quando ninguém escolhe", "Una opción. La primera vale cuando nadie elige")),
            ("    cold: yes or no", ("A box to tick", "Uma caixinha de marcar", "Una casilla para marcar"))],
    start="""app "My kiosk"
  currency: USD

memory
  list product
    name
    price: money
    stock: number
    kind: "Drink" "Food"

display
  screen "Products"
    table: product
""",
    answer="""app "My kiosk"
  currency: USD

memory
  list product
    name
    price: money
    stock: number
    kind: "Drink" "Food" "Dessert"
    cold: yes or no

display
  screen "Products"
    table: product
""",
    seed=GOODS,
    goals=[(("Add one more kind of product", "Adicione mais um tipo de produto", "Agrega un tipo más de producto"), '    kind: "Drink" "Food" "Dessert"', r'^    <kind>: "<Drink>",? *"<Food>",? *"[^"\n]+"'),
           (("Create a box that says whether it is served cold", "Crie uma caixinha que diz se é servido gelado", "Crea una casilla que diga si se sirve frío"), "    cold: yes or no", r"^    \w+: yes or no"),
           (("In the app, tick the box of a product", "No app, marque a caixinha de um produto", "En la app, marca la casilla de un producto"), "", "edit")]),

dict(slug="showing", art="glass", title=("Ways to show", "Jeitos de mostrar", "Formas de mostrar"),
    about=("The same products as a table or as cards, with a search.", "Os mesmos produtos em tabela ou em cartões, com busca.", "Los mismos productos en tabla o en tarjetas, con búsqueda."),
    text=("What you keep and how it is shown are separate things. Change one word and the same products look different. After `show` goes what should appear.",
          "O que você guarda e como aparece são coisas separadas. Mude uma palavra e os mesmos produtos ganham outra cara. Depois de `show` vai o que deve aparecer.",
          "Lo que guardas y cómo se muestra son cosas separadas. Cambia una palabra y los mismos productos se ven distintos. Después de `show` va lo que debe aparecer."),
    pieces=[("    cards: product", ("The products as cards", "Os produtos em cartões", "Los productos en tarjetas")),
            ("      show: name price", ("What appears. It goes inside, with two more spaces", "O que aparece. Vai dentro, com dois espaços a mais", "Lo que aparece. Va dentro, con dos espacios más")),
            ("      search: name", ("A search box, for what it is inside of", "Uma busca, para aquilo em que ela está dentro", "Una búsqueda, para aquello donde está dentro"))],
    start="""app "My kiosk"
  currency: USD

memory
  list product
    name
    price: money
    stock: number
    kind: "Drink" "Food"

display
  screen "Products"
    table: product
      show: name price kind
""",
    answer="""app "My kiosk"
  currency: USD

memory
  list product
    name
    price: money
    stock: number
    kind: "Drink" "Food"

display
  screen "Products"
    cards: product
      show: name price kind
      search: name
""",
    seed=GOODS,
    goals=[(("Change the table into cards", "Troque a tabela por cartões", "Cambia la tabla por tarjetas"), "    cards: product", r"^    cards: <product>"),
           (("Add a search by name", "Adicione uma busca pelo nome", "Agrega una búsqueda por nombre"), "      search: name", r"^      search: .*<name>")]),

dict(slug="calculations", art="sum", title=("Let it do the math", "Deixe a conta com ele", "Que haga las cuentas"),
    about=("Calculations that are always up to date.", "Contas que estão sempre em dia.", "Cálculos que siempre están al día."),
    text=("With `=` you teach the app to work something out. You never have to update it: when a number changes, the result changes too.",
          "Com `=` você ensina o app a calcular alguma coisa. Nunca precisa atualizar: quando um número muda, o resultado muda também.",
          "Con `=` le enseñas a la app a calcular algo. Nunca tienes que actualizarlo: cuando cambia un número, cambia el resultado."),
    pieces=[("    worth = price * stock", ("A result, made from other fields", "Um resultado, feito de outros campos", "Un resultado, hecho de otros campos")),
            ("    low = stock < 5", ("A yes or no: are there fewer than 5?", "Um sim ou não: tem menos de 5?", "Un sí o no: ¿hay menos de 5?")),
            ("      highlight: low", ("Marks the ones where the answer is yes", "Destaca aqueles em que a resposta é sim", "Resalta los que tienen sí por respuesta"))],
    start="""app "My kiosk"
  currency: USD

memory
  list product
    name
    price: money
    stock: number
    kind: "Drink" "Food"
    worth = price * stock

display
  screen "Products"
    table: product
      show: name price stock worth
""",
    answer="""app "My kiosk"
  currency: USD

memory
  list product
    name
    price: money
    stock: number
    kind: "Drink" "Food"
    worth = price * stock
    low = stock < 5

display
  screen "Products"
    table: product
      show: name price stock worth
      highlight: low
""",
    seed=GOODS,
    goals=[(("Teach it what is running out: fewer than 5", "Ensine o que está acabando: menos de 5", "Enséñale qué se está acabando: menos de 5"), "    low = stock < 5", r"^    \w+ = <stock> *<=? *\d+"),
           (("Highlight those products in the table", "Destaque esses produtos na tabela", "Resalta esos productos en la tabla"), "      highlight: low", r"^      highlight: \w+")]),

dict(slug="summary", art="chart", title=("The big picture", "A visão geral", "El panorama"),
    about=("Large numbers and a chart, with one line each.", "Números grandes e um gráfico, com uma linha cada.", "Números grandes y un gráfico, con una línea cada uno."),
    text=("How much is there in total? `sum` adds up, `count` counts. Put the answer in large type, or in a chart, so you see it from the other side of the counter.",
          "Quanto tem no total? `sum` soma, `count` conta. Coloque a resposta em letras grandes ou em um gráfico, para ver do outro lado do balcão.",
          "¿Cuánto hay en total? `sum` suma, `count` cuenta. Pon la respuesta en letras grandes o en un gráfico, para verla desde el otro lado del mostrador."),
    pieces=[('    number: "Products" count(product)', ("A large number with a name", "Um número grande com um nome", "Un número grande con un nombre")),
            ("sum(product.worth)", ("Adds up one field of all of them", "Soma um campo de todos eles", "Suma un campo de todos ellos")),
            ("    chart: sum(product.worth) by kind", ("One bar for each kind", "Uma barra para cada tipo", "Una barra para cada tipo"))],
    start="""app "My kiosk"
  currency: USD

memory
  list product
    name
    price: money
    stock: number
    kind: "Drink" "Food"
    worth = price * stock

display
  screen "Summary"
    number: "Products" count(product)
""",
    answer="""app "My kiosk"
  currency: USD

memory
  list product
    name
    price: money
    stock: number
    kind: "Drink" "Food"
    worth = price * stock

display
  screen "Summary"
    number: "Products" count(product)
    number: "In stock" sum(product.worth)
    chart: sum(product.worth) by kind
""",
    seed=GOODS,
    goals=[(("Show how much everything in stock is worth", "Mostre quanto vale tudo que está em estoque", "Muestra cuánto vale todo lo que hay en existencias"), '    number: "In stock" sum(product.worth)', r'^    number: "[^"\n]*",? *sum\(<product>\.<worth>\)'),
           (("Add a chart by kind", "Adicione um gráfico por tipo", "Agrega un gráfico por tipo"), "    chart: sum(product.worth) by kind", r"^    chart: .+ by (?:<product>\.)?<kind>")]),

dict(slug="orders", art="board", title=("Orders on a board", "Pedidos em um quadro", "Pedidos en un tablero"),
    about=("Link one thing to another, and drag cards between columns.", "Ligue uma coisa a outra e arraste cartões entre colunas.", "Conecta una cosa con otra y arrastra tarjetas entre columnas."),
    text=("An order is for a product, so one points to the other. From the order you reach the price with a dot: `product.price`. And a choice like `stage` can become the columns of a board.",
          "Um pedido é de um produto, então um aponta para o outro. Do pedido você chega ao preço com um ponto: `product.price`. E uma escolha como `stage` pode virar as colunas de um quadro.",
          "Un pedido es de un producto, así que uno apunta al otro. Desde el pedido llegas al precio con un punto: `product.price`. Y una opción como `stage` puede ser las columnas de un tablero."),
    pieces=[("    product: one product", ("Points to one product of the list", "Aponta para um produto da lista", "Apunta a un producto de la lista")),
            ("    bill = product.price * quantity", ("Uses the price of that product", "Usa o preço daquele produto", "Usa el precio de ese producto")),
            ("    board: order by stage", ("One column for each stage", "Uma coluna para cada etapa", "Una columna para cada etapa"))],
    start="""app "My kiosk"
  currency: USD

memory
  list product
    name
    price: money
    stock: number
    kind: "Drink" "Food"

  list order
    customer
    product: one product
    quantity: number
    stage: "Waiting" "Ready"
    bill = product.price * quantity

display
  screen "Orders"
    board: order by stage
      show: customer product bill
""",
    answer="""app "My kiosk"
  currency: USD

memory
  list product
    name
    price: money
    stock: number
    kind: "Drink" "Food"

  list order
    customer
    product: one product
    quantity: number
    stage: "Waiting" "Ready" "Delivered"
    bill = product.price * quantity

display
  screen "Orders"
    board: order by stage
      show: customer product bill
""",
    seed=ORDERS,
    goals=[(("In the app, drag an order to another column", "No app, arraste um pedido para outra coluna", "En la app, arrastra un pedido a otra columna"), "", "edit"),
           (("Add a third column, for what was delivered", "Adicione uma terceira coluna, para o que foi entregue", "Agrega una tercera columna, para lo entregado"), '    stage: "Waiting" "Ready" "Delivered"', r'^    <stage>: "<Waiting>",? *"<Ready>",? *"[^"\n]+"')]),

dict(slug="reacting", art="switch", title=("A screen that reacts", "Uma tela que reage", "Una pantalla que reacciona"),
    about=("Draw your own list, and show things only when they matter.", "Desenhe sua própria lista e mostre coisas só quando importam.", "Dibuja tu propia lista y muestra cosas solo cuando importan."),
    text=("Want a list of your own? `for each` repeats what is under it for each order. `if` shows something only in some cases. And a `temporary` is what the app remembers only while it is open, like a box that is ticked.",
          "Quer uma lista do seu jeito? O `for each` repete o que está embaixo dele para cada pedido. O `if` mostra algo só em alguns casos. E um `temporary` é o que o app lembra só enquanto está aberto, como uma caixinha marcada.",
          "¿Quieres una lista a tu manera? `for each` repite lo que tiene debajo para cada pedido. `if` muestra algo solo en algunos casos. Y un `temporary` es lo que la app recuerda solo mientras está abierta, como una casilla marcada."),
    pieces=[("  temporary only_waiting = no", ("Something remembered for now. It goes in `memory`", "Algo lembrado por enquanto. Vai em `memory`", "Algo que se recuerda por ahora. Va en `memory`")),
            ("    for each o in order", ("For each order, calling it `o`…", "Para cada pedido, chamado aqui de `o`…", "Para cada pedido, llamado aquí `o`…")),
            ('        if o.stage is "Ready"', ("…only when it is ready", "…só quando estiver pronto", "…solo cuando esté listo"))],
    start="""app "My kiosk"
  currency: USD

memory
  list product
    name
    price: money
    stock: number
    kind: "Drink" "Food"

  list order
    customer
    product: one product
    quantity: number
    stage: "Waiting" "Ready"
    bill = product.price * quantity

  temporary only_waiting = no

display
  screen "Orders"
    checkbox: only_waiting "Only waiting"
    for each o in order where not only_waiting or stage is "Waiting"
      box
        subtitle: o.customer
        text: o.product.name
""",
    answer="""app "My kiosk"
  currency: USD

memory
  list product
    name
    price: money
    stock: number
    kind: "Drink" "Food"

  list order
    customer
    product: one product
    quantity: number
    stage: "Waiting" "Ready"
    bill = product.price * quantity

  temporary only_waiting = no

display
  screen "Orders"
    checkbox: only_waiting "Only waiting"
    for each o in order where not only_waiting or stage is "Waiting"
      box
        subtitle: o.customer
        text: o.product.name
        if o.stage is "Ready"
          text: "Call the customer!"
""",
    seed=ORDERS,
    goals=[(("In the app, tick the box and see the list change", "No app, marque a caixinha e veja a lista mudar", "En la app, marca la casilla y mira cambiar la lista"), "", "check"),
           (("Inside the box, show a warning only on orders that are ready", "Dentro do `box`, mostre um aviso só nos pedidos prontos", "Dentro del `box`, muestra un aviso solo en los pedidos listos"), '        if o.stage is "Ready"\n          text: "Call the customer!"', r'^ {6,}if o\.<stage> is "<Ready>"\n +\w+: ')]),

dict(slug="actions", art="tap", title=("Buttons that do things", "Botões que fazem coisas", "Botones que hacen cosas"),
    about=("Sell with one press, and stop when there is nothing left.", "Venda com um clique e pare quando não tiver mais.", "Vende con un clic y detente cuando no quede nada."),
    text=("An `action`, inside `logic`, is a list of steps, from top to bottom. A button runs it with `do`. Here, selling takes one from the stock and shows a message.",
          "Uma `action`, dentro de `logic`, é uma lista de passos, de cima para baixo. Um botão executa com `do`. Aqui, vender tira um do estoque e mostra uma mensagem.",
          "Una `action`, dentro de `logic`, es una lista de pasos, de arriba abajo. Un botón la ejecuta con `do`. Aquí, vender quita uno de las existencias y muestra un mensaje."),
    pieces=[("  action sell(p)", ("Steps with a name. `p` is the product it receives", "Passos com um nome. `p` é o produto que ela recebe", "Pasos con un nombre. `p` es el producto que recibe")),
            ("    p.stock -= 1", ("Takes one away", "Tira um", "Quita uno")),
            ('    stop "Sold out!"', ("Ends there and says why", "Para ali e diz o motivo", "Termina ahí y dice por qué"))],
    start="""app "My kiosk"
  currency: USD

memory
  list product
    name
    price: money
    stock: number
    kind: "Drink" "Food"

display
  screen "Counter"
    for each p in product
      row
        text: p.name
        text: p.stock + " left"
        space
        button: "Sell one" do sell(p)

logic
  action sell(p)
    p.stock -= 1
    show "Sold: " + p.name
""",
    answer="""app "My kiosk"
  currency: USD

memory
  list product
    name
    price: money
    stock: number
    kind: "Drink" "Food"

display
  screen "Counter"
    for each p in product
      row
        text: p.name
        text: p.stock + " left"
        space
        button: "Sell one" do sell(p)

logic
  action sell(p)
    if p.stock is 0
      stop "Sold out!"
    p.stock -= 1
    show "Sold: " + p.name
""",
    seed=GOODS,
    goals=[(("In the app, sell something", "No app, venda alguma coisa", "En la app, vende algo"), "", "press"),
           (("Before taking one away, stop if there are none left", "Antes de tirar um, pare se não tiver mais nenhum", "Antes de quitar uno, detente si no queda ninguno"), '    if p.stock is 0\n      stop "Sold out!"', r'^    if p\.<stock> (?:is 0|<= 0|< 1)\n      stop "[^"\n]+"\n(?:.*\n)*?    p\.<stock> -= 1')]),

dict(slug="looks", art="umbrella", title=("Your colors", "As suas cores", "Tus colores"),
    about=("Give the whole app a look with one line.", "Dê uma cara ao app inteiro com uma linha.", "Dale un estilo a toda la app con una línea."),
    text=("This is everything you learned, in one app. Now make it yours: `design` says how it looks. One color is enough, and rio picks others that go with it.",
          "Aqui está tudo que você aprendeu, em um app só. Agora deixe com a sua cara: `design` diz como ele aparece. Uma cor basta, e o rio escolhe outras que combinam.",
          "Aquí está todo lo que aprendiste, en una sola app. Ahora hazla tuya: `design` dice cómo se ve. Un color basta, y rio elige otros que combinan."),
    pieces=[("design", ("How things look", "A aparência das coisas", "Cómo se ven las cosas")),
            ("  app", ("The look of the whole app", "A aparência do app inteiro", "El aspecto de toda la app")),
            ("    accent: #0b7a75", ("The main color. Try `orange` or `crimson` too", "A cor principal. Teste também `orange` ou `crimson`", "El color principal. Prueba también `orange` o `crimson`")),
            ("    tabs: side", ("Puts the tabs on the side", "Coloca as abas ao lado", "Pone las pestañas al lado"))],
    start="""app "My kiosk"
  currency: USD

memory
  list product
    name
    price: money
    stock: number
    kind: "Drink" "Food"
    worth = price * stock
    low = stock < 5

  list order
    customer
    product: one product
    quantity: number
    stage: "Waiting" "Ready" "Delivered"
    bill = product.price * quantity

display
  screen "Orders"
    number: "To receive" sum(order.bill where stage is not "Delivered")
    number: "In stock" sum(product.worth)
    board: order by stage
      show: customer product bill

  screen "Counter"
    grid: 2
      for each p in product
        box
          row
            subtitle: p.name
            space
            text: money(p.price)
          text: p.stock + " left"
          button: "Sell one" do sell(p)

  screen "Products"
    chart: sum(product.worth) by kind
    table: product
      show: name price stock
      search: name
      highlight: low

logic
  action sell(p)
    if p.stock is 0
      stop "Sold out!"
    p.stock -= 1
    show "Sold: " + p.name

design
  app
    accent: #0b7a75
""",
    answer=None,
    seed=ORDERS,
    goals=[(("Change the main color", "Mude a cor principal", "Cambia el color principal"), "    accent: crimson", r"^    accent: (?!#0b7a75\b)(?:#[0-9a-fA-F]{6}|#[0-9a-fA-F]{3}|[a-z]{3,})\s*$"),
           (("Put the tabs on the side", "Coloque as abas ao lado", "Pon las pestañas al lado"), "    tabs: side", r"^    tabs: side")]),
]
LESSONS[-1]["answer"] = LESSONS[-1]["start"].replace("accent: #0b7a75", "accent: crimson\n    tabs: side")

SAYS = {
    "learn": ("Learn", "Aprender", "Aprender"),
    "title": ("Introductory rio course", "Curso introdutório de rio", "Curso introductorio de rio"),
    "tab": ("Introductory rio course: free, hands-on, in 10 short lessons", "Curso introdutório de rio: prático e grátis, em 10 lições curtas", "Curso introductorio de rio: práctico y gratis, en 10 lecciones cortas"),
    "about": ("A free course to learn the rio language from zero. You make a real app, step by step, right in the browser, and see it change as you type.",
              "Um curso grátis para aprender a linguagem rio do zero. Você faz um app de verdade, passo a passo, no navegador, e vê tudo mudar enquanto digita.",
              "Un curso gratis para aprender el lenguaje rio desde cero. Haces una app de verdad, paso a paso, en el navegador, y la ves cambiar mientras escribes."),
    "lead": ("Ten short lessons down the river to the beach. On the way you make the till of a kiosk: products, orders, sales. No experience needed, and nothing to install.",
             "Dez lições curtas, descendo o rio até a praia. No caminho você faz o caixa de um quiosque: produtos, pedidos, vendas. Não precisa saber nada antes, nem instalar nada.",
             "Diez lecciones cortas, río abajo hasta la playa. En el camino haces la caja de un quiosco: productos, pedidos, ventas. No necesitas experiencia ni instalar nada."),
    "start": ("Start the course", "Começar o curso", "Empezar el curso"), "go on": ("Continue", "Continuar", "Continuar"), "again": ("See it again", "Rever o curso", "Verlo otra vez"),
    "sea": ("You got to the sea", "Você chegou ao mar", "Llegaste al mar"),
    "sea text": ("This is the app you will have made by the end. Go ahead, it works: drag an order, sell something.",
                 "Este é o app que você terá feito no final. Pode mexer, ele funciona: arraste um pedido, venda alguma coisa.",
                 "Esta es la app que habrás hecho al final. Adelante, funciona: arrastra un pedido, vende algo."),
    "sea head": ("Where the river ends", "Onde o rio termina", "Donde termina el río"),
    "lesson": ("Lesson {} of 10", "Lição {} de 10", "Lección {} de 10"), "do": ("Your turn", "Sua vez", "Te toca"), "hint": ("Hint", "Dica", "Pista"),
    "in app": ("This one is done in the app, not in the code.", "Este é feito no app, não no código.", "Este se hace en la app, no en el código."),
    "show": ("Show me how", "Mostre como", "Muéstrame cómo"), "reset": ("Start this lesson over", "Recomeçar esta lição", "Empezar de nuevo esta lección"),
    "next": ("Next lesson", "Próxima lição", "Siguiente lección"), "back": ("Back", "Voltar", "Atrás"), "all": ("All lessons", "Todas as lições", "Todas las lecciones"),
    "well": ("The sun is up. Well done!", "O sol nasceu. Muito bem!", "Salió el sol. ¡Muy bien!"),
    "finish": ("Finish the course", "Terminar o curso", "Terminar el curso"),
    "end": ("You made a whole app", "Você fez um app inteiro", "Hiciste una app completa"),
    "end text": ("Products, orders, calculations, buttons and your own colors. It is all in one file, and it is yours to keep.",
                 "Produtos, pedidos, contas, botões e as suas cores. Está tudo em um arquivo, e ele é seu.",
                 "Productos, pedidos, cálculos, botones y tus colores. Todo está en un archivo, y es tuyo."),
    "download": ("Download my app", "Baixar meu app", "Descargar mi app"), "file": ("my-kiosk.rio", "meu-quiosque.rio", "mi-quiosco.rio"),
    "open": ("Open in the playground", "Abrir no playground", "Abrir en el playground"),
    "after": ('To use it every day, <a href="{}">install rio</a> and double-click the file. To change it without writing code, ask an AI:', 'Para usar todo dia, <a href="{}">instale o rio</a> e dê dois cliques no arquivo. Para mudar sem escrever código, peça a uma IA:', 'Para usarla todos los días, <a href="{}">instala rio</a> y haz doble clic en el archivo. Para cambiarla sin escribir código, pídeselo a una IA:'),
    "ask": ("Here is my app. Add a screen with what I sold each day.", "Este é o meu app. Adicione uma tela com o que vendi em cada dia.", "Esta es mi app. Agrega una pantalla con lo que vendí cada día."),
    "scene": ("A kiosk on the beach, with the sea and the mountains of Rio behind it", "Um quiosque na praia, com o mar e as montanhas do Rio ao fundo", "Un quiosco en la playa, con el mar y las montañas de Río detrás"),
    "work": ("The code and the app of this lesson", "O código e o app desta lição", "El código y la app de esta lección"),
    "code": ("The code this lesson starts with", "O código com que esta lição começa", "El código con el que empieza esta lección"),
    "home": ("Learn it in 10 short lessons", "Aprenda em 10 lições curtas", "Aprende en 10 lecciones cortas"),
    "free": ("A free lesson of the rio language, done right in your browser.", "Uma lição grátis da linguagem rio, feita direto no navegador.", "Una lección gratis del lenguaje rio, hecha en tu navegador."),
    "done": ("done", "concluída", "terminada"),
}

# Drawings, in a square of 64.
def _line(d, w=5, c="currentColor"):
    return f'<path d="{d}" fill="none" stroke="{c}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round"/>'


GOLD = "var(--gold)"
ART = {
    "sun": f'<path d="M16 40a16 16 0 0 1 32 0z" fill="{GOLD}"/>' + _line("M32 13v3M13 21l2 2M51 21l-2 2") + _line("M10 48q5.500 -5 11 0t11 0t11 0t11 0", 4.5),
    "list": f'<circle cx="17" cy="20" r="4" fill="{GOLD}"/><circle cx="17" cy="33" r="4" fill="{GOLD}"/><circle cx="17" cy="46" r="4" fill="{GOLD}"/>' + _line("M28 20h21M28 33h21M28 46h14"),
    "coconut": f'<path d="M14 31h36a18 18 0 0 1 -36 0z" fill="{GOLD}"/>' + _line("M34 30L41 12h8", 4.5) + _line("M12 31h40", 4.5),
    "glass": f'<circle cx="28" cy="28" r="13" fill="none" stroke="{GOLD}" stroke-width="5"/>' + _line("M38 38L50 50", 6),
    "sum": _line("M13 32h14M20 25v14", 5) + _line("M37 27h14M37 37h14", 5, GOLD),
    "chart": _line("M12 51h40", 4.5) + f'<rect x="15" y="31" width="9" height="15" rx="2.500" fill="currentColor"/><rect x="28" y="21" width="9" height="25" rx="2.500" fill="{GOLD}"/><rect x="41" y="13" width="9" height="33" rx="2.500" fill="currentColor"/>',
    "board": f'<rect x="12" y="14" width="17" height="14" rx="3.500" fill="currentColor"/><rect x="12" y="33" width="17" height="14" rx="3.500" fill="currentColor"/><rect x="35" y="21" width="17" height="14" rx="3.500" fill="{GOLD}" transform="rotate(7 43 28)"/>',
    "switch": f'<rect x="11" y="21" width="42" height="23" rx="11.500" fill="none" stroke="currentColor" stroke-width="5"/><circle cx="41.500" cy="32.500" r="6.500" fill="{GOLD}"/>',
    "tap": f'<rect x="10" y="15" width="44" height="20" rx="7" fill="{GOLD}"/>' + '<path d="M31 27l15 13.500l-7.500 .8l4 8.200l-4.700 2.200l-3.800 -8.200l-5 5.200z" fill="currentColor" stroke="var(--night)" stroke-width="2" stroke-linejoin="round"/>',
    "umbrella": f'<path d="M11 32a21 19 0 0 1 42 0z" fill="{GOLD}"/><path d="M25 32q0 -15 7 -19q7 4 7 19z" fill="currentColor"/>' + _line("M32 32v20", 4.5) + _line("M22 52h20", 4.5),
}


def art(name):
    return f'<svg viewBox="0 0 64 64" aria-hidden="true">{ART[name]}</svg>'


# The kiosk on the beach, for the first page.
SCENE = '''<svg class="scene" viewBox="0 0 1440 520" preserveAspectRatio="xMaxYMax slice" role="img" aria-label="%s">
<defs><linearGradient id="sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#23265c"/><stop offset=".45" stop-color="#4a4a9c"/><stop offset=".72" stop-color="#a5659c"/><stop offset=".9" stop-color="#ee9a6b"/></linearGradient>
<linearGradient id="sea" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#5a5aa8"/><stop offset="1" stop-color="#33367a"/></linearGradient></defs>
<rect width="1440" height="520" fill="url(#sky)"/><circle cx="905" cy="318" r="74" fill="#f4bd57"/>
<path d="M430 372C520 356 560 322 640 326C720 330 760 352 830 350C930 346 1000 366 1100 372z" fill="#7d5596" opacity=".8"/>
<path d="M960 372C985 338 1005 326 1032 326C1056 326 1066 338 1080 340C1086 288 1102 226 1138 226C1178 226 1188 312 1206 346C1216 362 1230 370 1250 372z" fill="#23265c"/>
<rect y="370" width="1440" height="150" fill="url(#sea)"/>
<g fill="#f4bd57"><rect x="836" y="380" width="138" height="5" rx="2.500" opacity=".85"/><rect x="856" y="392" width="96" height="5" rx="2.500" opacity=".6"/><rect x="872" y="404" width="60" height="5" rx="2.500" opacity=".4"/></g>
<path d="M0 470C180 440 420 452 640 444C900 434 1180 420 1440 430V520H0z" fill="#fbf6ec" opacity=".5"/><path d="M0 482C200 452 420 464 640 456C900 446 1180 432 1440 442V520H0z" fill="#e8c58f"/>
<g transform="translate(1120 262)"><ellipse cx="118" cy="214" rx="170" ry="11" fill="#23265c" opacity=".18"/>
<path d="M22 66V206M214 66V206" stroke="#fbf6ec" stroke-width="9" stroke-linecap="round"/>
<rect x="6" y="134" width="224" height="76" rx="9" fill="#3a3f86"/><rect x="-4" y="122" width="244" height="17" rx="8" fill="#fbf6ec"/>
<path d="M30 0H206L240 58H-4z" fill="#fbf6ec"/><path d="M30 0H59L45 58H-4zM89 0H118V58H94zM147 0H177L191 58H143z" fill="#f4bd57"/>
<path d="M-4 58a24.400 15 0 0 0 48.800 0a24.400 15 0 0 0 48.800 0a24.400 15 0 0 0 48.800 0a24.400 15 0 0 0 48.800 0a24.400 15 0 0 0 48.800 0z" fill="#fbf6ec"/>
<g transform="translate(66 150) scale(2.450)"><path d="M3 18V11.500C3 7 6 4.600 10.500 4.600M19 18V5M19 -3" fill="none" stroke="#fbf6ec" stroke-width="5" stroke-linecap="round"/><circle cx="19" cy="-2" r="0" fill="#f4bd57"/><circle cx="33" cy="11.300" r="6.400" fill="none" stroke="#fbf6ec" stroke-width="5"/></g>
<circle cx="113" cy="149" r="6" fill="#f4bd57"/>
<g fill="#2f9e94"><circle cx="44" cy="108" r="15"/><circle cx="72" cy="109" r="14"/></g><path d="M46 95l7 -20h9" fill="none" stroke="#f4bd57" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/>
<rect x="156" y="88" width="20" height="35" rx="4" fill="#fbf6ec" opacity=".9"/><rect x="159" y="100" width="14" height="20" rx="2" fill="#e8982a"/><rect x="184" y="94" width="18" height="29" rx="4" fill="#fbf6ec" opacity=".9"/><rect x="187" y="106" width="12" height="14" rx="2" fill="#c8536a"/></g>
<g transform="translate(985 330)"><path d="M0 0V148" stroke="#fbf6ec" stroke-width="6" stroke-linecap="round"/><path d="M-78 34C-70 -14 -34 -30 0 -30S70 -14 78 34z" fill="#c8536a"/><path d="M-30 34C-26 -8 -12 -30 0 -30S26 -8 30 34z" fill="#fbf6ec"/></g>
</svg>'''

# The sun of a lesson: it comes out of the sea as things get done.
DAWN = '''<svg class="dawn" viewBox="0 0 400 118" preserveAspectRatio="xMidYMax slice" aria-hidden="true"><rect class="night" width="400" height="118"/><rect class="day" width="400" height="118"/>
<circle class="sun" cx="150" cy="58" r="30"/><path d="M0 92C40 74 66 78 100 84C130 88 200 90 230 92zM236 92C250 76 262 70 276 70C288 70 293 76 300 77C303 50 311 22 329 22C349 22 354 62 363 79C368 87 374 91 384 92z" class="hill"/>
<rect class="water" y="90" width="400" height="28"/><path d="M20 101h40M96 108h26M210 101h54M318 109h44" class="shine"/></svg>'''


def check(tongue):
    """Nothing to do is done before starting, and everything is with the answer."""
    for l in LESSONS:
        for _, _, how in l["goals"]:
            if how[0] in "^":
                p = re.compile(pattern(how, tongue), re.M)
                assert not p.search(local(l["start"], tongue)), (l["slug"], how, "already done")
                assert p.search(local(l["answer"], tongue)), (l["slug"], how, "not in the answer")


def for_page(p):
    """The same pattern for the browser, where a letter with an accent isn't a letter unless told so."""
    return p.replace(r"[^\W\d]", r"[\p{L}_]").replace(r"\w", r"[\p{L}\p{N}_]")


def pattern(how, tongue):
    return re.sub(r"<([^<>=!]+!?)>", lambda m: re.escape(TEXTS[m[1]][tongue - 1] if tongue and m[1] in TEXTS else local(m[1], tongue)).replace(r"\ ", " "), how)
