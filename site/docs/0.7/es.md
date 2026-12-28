# Inicio

##  | Empezar | Empieza con rio

rio es un lenguaje pequeño para apps personales. Una app es un archivo `.rio`: describes lo que guardas y lo que quieres ver, y rio hace la ventana, los formularios y los datos cifrados.

### 1. Instala rio

rio funciona en Windows 10 y 11. [Descarga el instalador]({SETUP}), ábrelo y haz clic en **Instalar**. No pide permisos de administrador.

O abre PowerShell, pega esto y presiona Enter:

```
{COMMAND}
```

En Linux, pega esto en la terminal. Funciona en Ubuntu, Fedora, Mint, Debian y otros, en procesadores Intel y AMD:

```
{COMMAND_LINUX}
```

rio aún no tiene firma digital, así que Windows puede mostrar una advertencia. ¿Aún no quieres instalarlo? [Pruébalo en el navegador](playground).

### 2. Pídele una app a una IA

Envía esto a Claude, ChatGPT, Gemini u otra IA. El enlace le enseña el lenguaje completo.

```
{HOME}llms-full.txt

Haz una app rio para cuidar mis plantas: cuándo regué cada una y cuáles tienen sed hoy.
```

### 3. Ábrela

En rio, haz clic en **Nuevo proyecto**, pega el código y haz clic en **Guardar**. O guárdalo como archivo, por ejemplo `plantas.rio`, y haz doble clic en él.

### Lee tu primera app

No necesitas escribir rio para usarlo, pero está hecho para leerse. Esta es la app más pequeña:

```text
app "Hello"

screen "Home"
  text: "Hello World"
```

Y esta guarda clientes, muestra un tablero para arrastrarlos por las etapas de la venta, suma el pronóstico y marca a quién se olvidó:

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

Cada línea dice qué hay, nunca cómo hacerlo. Los formularios para agregar y editar, la búsqueda y el arrastre vienen listos.

## rules | Reglas del archivo | Sintaxis de rio: las reglas de un archivo .rio

La sintaxis de rio en una página: bloques, sangría, nombres, textos y los ajustes de una app.

- El archivo empieza con `app "Nombre"` y tiene al menos una `screen`. Todo lo demás es opcional.
- Lo que pertenece a una línea va debajo con una sangría de dos espacios. No se permiten tabulaciones.
- No hay comentarios.
- Los nombres usan letras minúsculas, números y `_`: `next_visit` se muestra como "Next visit". Los textos entre comillas pueden estar en cualquier idioma.
- Estos no pueden ser nombres: `id today now days in and or not where by app screen empty yes no true false if then else for while return this with as`.
- El orden de los bloques no importa. Algo se puede usar antes de la línea que lo crea.
- Un texto va entre comillas: `"Hola"`. Dentro, `\"` es una comilla y `\n` una línea nueva. Un texto de muchas líneas va entre `"""` y `"""`.
- Los paréntesis y corchetes pueden ocupar varias líneas, así que una lista, mapa o llamada larga se puede cortar después de cualquier coma.

Los bloques que pueden empezar una línea sin sangría:

| Bloque | Qué es |
|---|---|
| `app "Nombre"` | El nombre y, debajo, los ajustes de la app |
| `data client` | Un tipo de registro que se guarda |
| `total forecast = ...` | Un cálculo sobre todo |
| `state search = ""` | Un valor de la pantalla, que se mantiene mientras la app está abierta |
| `function name(a, b)` | Un cálculo con pasos, que da un valor |
| `action name(a, b)` | Pasos que cambian algo |
| `screen "Nombre"` | Lo que se muestra |
| `style name` y `theme` | El aspecto de las cosas |
| `route GET /path` | Una dirección de la API de la propia app |
| `every 10 minutes` | Algo que se hace cada cierto tiempo |
| `start` | Pasos que se hacen una vez, cuando la app se abre |

Los ajustes van debajo de `app`, cada uno en su línea, y todos son opcionales:

```text
app "Shop"
  currency: USD
  connects: api.example.com, *.example.org
  secrets: service_key
  api: 8080
```

# Datos

## data | Datos | Datos en rio: registros, campos y enlaces

Cómo guardar registros en rio: campos sin tipos, opciones, fechas, dinero, fotos y enlaces entre registros.

Un `data` para cada tipo de cosa, con el nombre en singular. Escribe sus campos separados por comas, en tantas líneas como quieras. El primer campo es el título del registro. Los formularios para agregar, editar y eliminar ya vienen hechos.

No hay tipos que declarar. rio deduce qué es cada campo. Lo hace con nombres en inglés, por eso aparecen así:

| Campo | Cómo lo sabe rio |
|---|---|
| Casilla | Sus opciones son exactamente `no, yes`: `paid: no, yes` |
| Opción | Tiene opciones: `stage: Lead, In progress, Won`. La primera es la predeterminada |
| Un registro de otro data | Tiene el nombre de ese data: `company` en `person`. O dilo: `seller: one person` |
| Lista de otros registros | Es el plural de otro data: `notes` en `client` guarda muchos `note`. Cuando el plural no es regular, dilo: `staff: many person` |
| Fecha | El nombre es o termina en `date`, `birthday` o `deadline`, o se compara con `today` u otra fecha. Un campo llamado exactamente `date` empieza con la fecha de hoy |
| Número | Se usa en `sum` o `average`, se multiplica, se divide o se compara con un número |
| Dinero | Un número con un nombre como `price`, `value`, `amount`, `cost`, `salary`, `budget`, `fee` o `balance`, cuando la app tiene `currency` |
| Teléfono, correo | El nombre es o termina en `phone`, `mobile`, `whatsapp` o `email` |
| Texto largo | El nombre es o termina en `text`, `description`, `details` o `comments` |
| Imagen, video, sonido, archivo | El nombre es o termina en `photo`, `image`, `picture`, `logo`, `video`, `audio`, `file`, `attachment` o `document`. Se guardan dentro de los datos cifrados |
| Texto corto | Todo lo demás |

Cuando eso no basta, dilo en una línea propia: `weight: number`. Las palabras son `text`, `long_text`, `number`, `money`, `date`, `phone`, `email`, `password`, `image`, `video`, `audio`, `file`, `one <data>` y `many <data>`.

Los registros se enlazan de dos formas, y ambas se pueden usar juntas:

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

`company` en `person` se elige de una lista en el formulario. Desde una persona, `company.name` llega a la empresa. Desde una empresa, `people` y `deals` son los registros que apuntan a ella. Una lista sin un campo que apunte de vuelta, como `notes` en el primer ejemplo, se llena desde dentro del registro al que pertenece.

La persona puede escribir cualquier cosa en cualquier campo. Una suma deja fuera lo que no es un número y lo avisa.

## calculations | Cálculos | Cálculos en rio: fórmulas, totales y funciones

Fórmulas, sumas, filtros, fechas y todas las funciones del lenguaje rio, con ejemplos.

Dentro de un `data`, un cálculo es sobre un registro. Un `total` va fuera y es sobre todo:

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
| Cuentas | `+ - * /`, `%` para el resto de una división, y paréntesis |
| Comparar | `== != < > <= >=` |
| Combinar | `and`, `or`, `not` |
| Uno entre varios | `stage in (Lead, Talking)`, o `x in list` |
| Elegir | `if late then "Atrasado" else "A tiempo"` |
| Opciones | Escritas tal cual: `stage == Won`. Entre comillas cuando tienen un espacio: `stage == "In progress"` |
| Textos | `+` une: `"Hola " + name`. Los números y las fechas también se unen. Dos números se suman, aunque se hayan escrito como texto |
| Fechas | `today`, `now`, `today - 14 days`. Una fecha menos otra da días |
| Sí y no | `yes`, `no`, `paid`, `not paid` |
| Nada | `empty`. Usa `not x` para preguntar si algo está vacío |
| Listas | `[1, 2, 3]`, `list[0]` es el primer elemento y `list[-1]` el último |
| Valores con nombre | `{name: "Ana", age: 30}`, se leen con `person.name` o `person["name"]` |
| Registros | `client where stage == Won sort name limit 10`. Agrega `down` para ordenar desde el mayor: `sort value down` |
| Sobre muchos | `sum`, `count`, `average`, `min`, `max`, `first`, `last` |

Cómo funcionan las funciones sobre muchos registros:

- `sum(client.value)` usa todos los clientes. Dentro de `data client`, `count(notes)` usa solo las notas de ese cliente.
- `where` filtra: `count(client where stage == Won)`, `sum(deals.value where open)`. El filtro usa los nombres de los registros que se están mirando.
- Solo `count` funciona sin un campo. Las demás necesitan uno: `last(notes.date)`.
- `first` y `last` dan el valor menor y el mayor. Para fechas, son la más antigua y la más nueva.
- También funcionan con listas: `sum([1, 2, 3])`.

Al sumar o restar, un número vacío cuenta como 0. Al multiplicar o dividir, el resultado también queda vacío. Un valor vacío hace falsa cualquier comparación con `<` o `>`. Para incluir registros sin nada escrito, dilo: `count(notes) == 0 or last(notes.date) < today - 14 days`.

Otras funciones:

| | |
|---|---|
| Números | `round(x)`, `round(x, 2)`, `floor`, `ceil`, `abs`, `sqrt`, `power(x, y)`, `min(a, b)`, `max(a, b)`, `random()` de 0 a 1, `random(6)` de 1 a 6, `number("12,50")` |
| Textos | `upper`, `lower`, `trim`, `length`, `contains(text, part)`, `starts_with`, `ends_with`, `replace(text, old, new)`, `split(text, ",")`, `join(list, ", ")`, `slice(text, 0, 10)`, `text(x)` |
| Listas | `length`, `append(list, item)`, `slice(list, 0, 3)`, `reverse`, `unique`, `contains(list, item)`, `range(5)` es de 1 a 5, `range(0, 10, 2)` |
| Valores con nombre | `keys(x)`, `values(x)` |
| Registros | `find(client, 12)` da el cliente con ese `id`. Todo registro tiene un `id` |
| Fechas | `day(date)`, `weekday(date)` como `monday`, `month(date)` como `2027-01` y `year(date)`, así que `month(date) == month(today)` es este mes. `date("2027-01-31")`, `minutes_between(a, b)`, `format(now, "DD/MM/YYYY HH:mm")` |
| Mostrar | `money(x)` en la moneda de la app, `format(x, 2)` con dos decimales |
| Formatos | `json(x)`, `parse_json(text)`, `csv(list)`, `parse_csv(text)`, `url_encode`, `base64`, `from_base64` |
| Seguridad | `sha256(text)`, `hmac_sha256(key, text)`, `uuid()`, `hash_password(text)`, `check_password(text, hash)` |

# Pantallas

## screens | Pantallas | Pantallas en rio: tablas, tableros, formularios y más

Todo lo que puede mostrar una pantalla en rio: tablas, tableros, calendarios, gráficos, formularios, campos, diseños y ventanas.

Cada `screen "Nombre"` es una pestaña. `screen "Detalles" hidden` no tiene pestaña y se abre con `go`. Sus partes aparecen de arriba abajo:

| Parte | Qué hace |
|---|---|
| `title: "Hola"`, `subtitle:`, `text:` | Textos. Cualquier cálculo funciona: `text: "Total: " + money(sum(sale.worth))` |
| `code: value` | El texto exactamente como es, en una fuente de ancho fijo. Las listas y los valores con nombre se muestran como JSON |
| `image: "logo.png"`, `video:`, `audio:` | Un archivo junto al `.rio`, un campo de un registro o una dirección `https` |
| `link: "Sitio" to "https://example.com"` | Un enlace a una dirección, o a una pantalla: `link: "Volver" to "Inicio"` |
| `button: "Guardar" do save()` | Ejecuta una acción. Varios pasos van con sangría debajo en lugar de `do` |
| `input: search, "Buscar"` | Un campo que llena un estado. El texto después de la coma es la pista |
| `area: draft, "Mensaje"` | Lo mismo, con muchas líneas |
| `check: only_open, "Solo abiertas"` | Una casilla que pone un estado en `yes` o `no` |
| `select: city from ["Lima", "Lisboa"]` | Una opción de una lista, o de registros: `select: chosen from client` |
| `upload: document` | Permite elegir un archivo. `read_file(document)` da su texto |
| `row`, `column`, `box`, `grid: 3` | Contienen otras partes, con sangría debajo: lado a lado, apiladas, en una tarjeta, en columnas |
| `divider`, `space` | Una línea, y un espacio vacío que empuja lo que sigue hasta el final |
| `dialog: adding, "Nuevo cliente"` | Una ventana sobre la pantalla, abierta mientras el estado es verdadero |
| `form: client` | El formulario para agregar un registro. `form: selected` edita uno |
| `if`, `else if`, `else` | Muestran partes solo en algunos casos |
| `for c in client` | Repite partes para cada elemento de una lista |
| `number: "Abiertas", count(task where not done)` | Un valor en letras grandes. `number: forecast` muestra un `total` |
| `chart: sum(entry.amount) by category` | Una barra para cada grupo: un campo, un cálculo, `month(date)` o `year(date)` |
| `table: client(name, stage)` | Registros en filas. Las casillas se marcan ahí mismo |
| `cards: note(title, text)` | Los mismos registros como tarjetas |
| `board: deal(title, value) by stage` | Columnas de tarjetas para arrastrar. `stage` tiene que ser una opción |
| `calendar: bill(name, amount) by due_date` | Un mes, con cada registro en su día |

`input`, `area`, `check`, `select` y `upload` necesitan un `state`. Con `do`, un `input` se ejecuta al presionar Enter, y `check`, `select` y `upload` cuando cambian. Cualquier parte puede tener `do`, y así se le puede hacer clic: `box do choose(c)`.

`table`, `cards`, `board` y `calendar` ya tienen el botón para agregar y abren el registro al hacer clic. Los paréntesis dicen qué mostrar, y el primero es el título. Pueden mostrar solo algunos registros, `table: bill(name, amount) where not paid`, y estas líneas pueden ir justo después:

| Línea | Qué hace |
|---|---|
| `sort: due_date` | Ordena por un campo o cálculo. `sort: amount down` pone el mayor primero |
| `search: name, phone` | Un buscador en esos campos. Para `table` y `cards` |
| `highlight: late` | Marca los registros en los que un cálculo es verdadero. Para `table` y `cards` |
| `click: choose` | Ejecuta una acción con el registro, en lugar de abrir su formulario |

`table` y `cards` también muestran cualquier lista de valores con nombre, como la respuesta de un servicio: `table: answer.items(name, price)`, o `table: next_days()` con una función.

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

## styling | Apariencia | Apariencia en rio: temas, estilos y cualquier CSS

Cambia el aspecto de una app: temas, estilos con nombre, claro y oscuro, mouse encima, pantallas pequeñas y cualquier propiedad CSS.

Sin decir nada, toda app tiene el mismo aspecto limpio, en claro y en oscuro. Las partes se cuidan solas, así que escribe lo que hay y deja la apariencia para después, o para nunca:

- Siempre hay espacio entre dos partes, y lo que va junto, como un título y su texto, queda más cerca. Títulos, textos y etiquetas tienen tamaños que combinan, y las líneas no se hacen demasiado largas para leer.
- Los números, gráficos y botones sueltos que vienen uno tras otro comparten una fila. En una fila de botones, el primero se destaca. Los campos y los botones tienen la misma altura. Las filas se acomodan y las cuadrículas pasan a una columna en ventanas angostas.
- Un color basta: solo con `accent` o `background` en `theme`, los demás se crean para combinar. En una parte con fondo, las letras, líneas y botones cambian para que se puedan leer.
- Una `row`, `column` o `text` que recibe un fondo o un borde gana espacio interior y esquinas redondeadas por sí sola.

Lo que dice la app le gana a todo esto. Para cambiarlo, cualquier parte puede terminar con `as` y los nombres de estilos, `with` y ajustes, y `do`, en este orden:

```text
box as card, selected if chosen == c with padding: 20, hover_border_color: accent do choose(c)
```

Un ajuste es **cualquier propiedad CSS**, escrita con `_` en lugar de `-`: `display`, `position`, `top`, `grid_template_columns`, `grid_column`, `flex_direction`, `justify_content`, `z_index`, `transform`, `transition`, `overflow`, `background`, `aspect_ratio`, etcétera. Así que cualquier diseño que CSS pueda hacer es posible: flexbox, grid, posiciones fijas o absolutas, capas.

- Un número es en píxeles: `padding: 20`. Varios valores: `padding: 10 20`, `border: 1px solid line`. Otras unidades como en CSS: `width: 50%`, `height: 100vh`, `gap: 1.5rem`.
- Las palabras simples no necesitan comillas: `position: absolute`, `justify: space-between`. Todo lo que tenga paréntesis o comas va entre comillas: `background: "linear-gradient(120deg, #5b4bdb, #ff8a5c)"`.
- Los colores son `#hex`, nombres de CSS o los colores de la app, que siguen el claro y el oscuro: `accent`, `panel`, `page`, `ink`, `muted`, `line`, `danger`, `highlight`.
- Un valor se puede calcular: `color: if late then danger else ink`, `width: progress + "%"`.
- Un prefijo dice cuándo: `hover_`, `focus_`, `active_`, `dark_` para el aspecto oscuro y `phone_` para ventanas angostas: `phone_columns: "1fr"`.
- Nombres más cortos para los comunes: `size` (tamaño de la fuente), `weight`, `bold: yes`, `italic: yes`, `radius`, `shadow: yes`, `align`, `justify`, `grow: 1`, `wrap: yes`, `direction: column`, `columns: 3` o `columns: "200px 1fr"`, `rows`, `scroll: yes`.

Un `style` les da un nombre a los ajustes, para usarlos en muchos lugares. `theme` cambia toda la app. Una `screen` también acepta ajustes:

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

Ajustes de `theme`: `accent`, `background`, `panel`, `text`, `muted`, `line`, `danger`, `highlight`, `button`, `button_text`, `radius`, `font`, `size`, `width` (el ancho máximo del contenido), `mode` (`light` o `dark`, para permitir solo uno) y `tabs` (`top`, `side` o `hidden`).

Una fuente, imagen, video o sonido puede ser un archivo junto al `.rio`, con su nombre entre comillas: `font: "Inter.woff2"`, `image: "logo.png"`, `background: "paper.jpg"`. Estos archivos van dentro del programa cuando se comparte la app.

# Lógica

## logic | Lógica | Lógica en rio: estados, funciones y acciones

Estados, funciones y acciones en rio: condiciones, repeticiones, crear y cambiar registros, y manejar problemas.

Un `state` es un valor que la pantalla mantiene mientras la app está abierta: lo escrito en una búsqueda, qué registro está seleccionado, si una ventana está abierta. No se guarda.

Una `function` calcula con pasos y da un valor con `return`. Una `action` hace cosas: solo las acciones, los botones, las rutas y `every` pueden cambiar estados y registros.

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

Los pasos:

| Paso | Qué hace |
|---|---|
| `total = 0` | Le da un nombre a un valor, o cambia un estado. `+= -= *= /=` también funcionan |
| `item.stock = 5` | Cambia un campo de un registro, o un valor dentro de un valor con nombre |
| `if` / `else if` / `else` | Condiciones, con los pasos con sangría debajo |
| `for item in list` | Repite para cada elemento. Funciona con registros, listas y `range` |
| `while x > 0` | Repite mientras sea verdadero |
| `break`, `continue` | Sale de la repetición, o pasa a la siguiente vuelta |
| `return value` | Termina y da el valor |
| `try` / `otherwise problem` | Si algo debajo de `try` sale mal, ejecuta lo que está debajo de `otherwise`. `problem` es el mensaje |
| `add sale(quantity: 2)` | Crea un registro y lo devuelve: `s = add sale(quantity: 2)`. Para ponerlo en la lista de otro registro, di el dueño: `add note(text: "Hola", client: c)` |
| `delete record` | Elimina un registro, o cada uno de una lista |
| `show "Guardado"` | Un mensaje corto en la parte de abajo de la ventana |
| `stop "Completa el nombre."` | Se detiene y muestra el mensaje como un problema |
| `go "Clientes"` | Abre otra pantalla |
| `open record`, `open new client(name: "Ana")` | Abre el formulario de un registro, o de uno nuevo |
| `log value` | Escribe una nota debajo del código, en Código |
| `copy(text)`, `save_file("lista.csv", text)`, `wait(2)` | Copia un texto, guarda un archivo donde la persona elija, espera unos segundos |

Las funciones pueden llamarse a sí mismas. Una que nunca termina se detiene.

# Personas e internet

## services | Servicios en línea | Usar APIs en rio: solicitudes, claves y Claude

Habla con servicios de internet desde una app rio: permisos, claves cifradas, solicitudes y un ejemplo con Claude.

Una app solo habla con las direcciones de `connects`, y la persona tiene que permitirlo la primera vez. Las claves y contraseñas de los servicios nunca se escriben en el código: ponles un nombre en `secrets`, y rio se las pide a la persona, las guarda cifradas y no las vuelve a mostrar.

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

- `get`, `post`, `put`, `patch` y `remove` (para DELETE) reciben la dirección y, por nombre, cualquiera de estos: `query: {…}`, `headers: {…}`, `body:` (un valor con nombre o una lista va como JSON, un texto va tal cual), `form: {…}`, `timeout:` en segundos (60 si no se dice, 600 como máximo).
- La respuesta ya viene leída: JSON se vuelve valores con nombre y listas, así que `answer.items[0].name` funciona. Una imagen, sonido, video o PDF se vuelve un archivo que `image:` puede mostrar y un campo puede guardar.
- Cuando el servicio responde con un problema (400 o más), la acción se detiene y muestra lo que dijo el servicio. Para manejarlo tú, usa `try`, o agrega `full: yes` para recibir `{status, headers, body}` sin detenerse.
- Solo funcionan direcciones `https`, excepto para `localhost`. En `connects`, `*.example.com` permite toda dirección que termine así, y un puerto hay que decirlo: `localhost:3000`.
- Los secretos funcionan solo dentro de acciones, rutas y `every`. Unir uno a un texto lo mantiene secreto: `"Bearer " + service_key`.

Llamar a Claude, como en [`assistant.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/assistant.rio):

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

## accounts | Sesión y permisos | Login, pantallas privadas y permisos en rio

Haz que las personas inicien sesión en una app rio: contraseñas, roles, pantallas privadas, y quién puede ver, agregar, cambiar o eliminar.

`me()` es quien está usando la app, o nada cuando nadie inició sesión. Con eso, las pantallas, acciones y registros pueden ser solo para algunas personas:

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

| Escribe | Qué hace |
|---|---|
| `sign_in(person)` | Desde aquí, `me()` es este registro. Dura mientras la app está abierta |
| `sign_out()` | Nadie tiene la sesión iniciada |
| `password: password` | Un campo con contraseña. Solo se guarda una versión cifrada, y nunca se muestra. En el formulario, dejarlo vacío mantiene la que había |
| `check_password(typed, person.password)` | Si la contraseña es correcta |
| `screen "Members" when me().role == Admin` | La pantalla existe solo mientras la condición es verdadera. Cuando deja de serlo, la persona va a la primera pantalla que puede ver |
| `action clean() when me().role == Admin` | La acción solo funciona mientras la condición es verdadera |
| `allow see, add, change, delete: condition` | Debajo de un `data`, quién puede hacer cada cosa. En la condición, los campos son los del registro |

- Lo que no tiene `allow` está permitido. Los botones de agregar, editar y eliminar desaparecen cuando no están permitidos.
- Las pantallas muestran solo los registros que la persona puede ver. Las acciones pueden leer todos, porque el inicio de sesión lo necesita, pero agregar, cambiar y eliminar siguen el `allow`.
- Las rutas de la API y `every` no son una persona, así que las reglas de `allow` no se aplican a ellos.
- Alguien tiene que ser el primero: crea la primera cuenta en una pantalla que aparece mientras `count(member) == 0`, como hace [`team.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/team.rio).

Estas cuentas viven en una computadora y organizan quién hace qué en una app que varias personas usan ahí. El dueño de la computadora puede cambiar el archivo `.rio`, así que no le guardan un secreto a esa persona. Cuando las personas están en computadoras distintas, o no pueden confiar entre sí, usa Firebase o Supabase, donde las reglas están en el servicio.

## cloud | Firebase y Supabase | Conectar una app rio a Firebase o Supabase

Cuentas y datos compartidos en internet: dónde encontrar la clave pública, las reglas que protegen los datos y ejemplos completos.

Una app puede guardar cuentas y datos en internet, para compartirlos entre personas y computadoras. Pon el servicio debajo de `app`, con su clave pública:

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

Con Firebase solo cambia la línea debajo de `app`:

```text
app "Shared Tasks"
  firebase: "your-project-id", "your-web-api-key"

screen "Home"
  text: "The rest of the code is the same."
```

| Escribe | Qué hace |
|---|---|
| `sign_up(email, password)` | Crea una cuenta e inicia sesión. Si el servicio pide confirmar el correo antes, `me()` sigue vacío |
| `sign_in(email, password)`, `sign_out()` | La persona sigue con la sesión iniciada la próxima vez que se abre la app |
| `reset_password(email)` | El servicio envía un correo para elegir una contraseña nueva |
| `me()` | Tiene `id`, `email` y `role` |
| `cloud_list("tasks", filter: {done: no}, sort: "title", down: yes, limit: 50)` | Las filas de una tabla o colección. En `filter`, cada campo es igual al valor, o a uno de una lista. Solo el nombre es obligatorio |
| `cloud_get("tasks", id)` | Una fila, o nada |
| `cloud_add("tasks", {title: "Hola"})` | Crea una fila y la devuelve, con su `id` |
| `cloud_change("tasks", id, {done: yes})` | Cambia solo esos campos |
| `cloud_delete("tasks", id)` | La elimina |

- Funcionan en acciones, `start`, `every` y rutas. Guarda lo que llega en un `state` para mostrarlo. Nada llega solo: vuelve a cargar después de un cambio, y con `every 30 seconds` para ver lo que hicieron los demás.
- La dirección del servicio ya está permitida, sin `connects`. Lo que está en el servicio no está en los datos cifrados de la app, y necesita internet.
- Una app usa solo uno de los dos.

**La clave en el código es pública, y está bien.** Solo dice cuál es el proyecto. Lo que protege los datos son las reglas del servicio, así que hay que escribirlas antes de que alguien use la app. Las claves secretas (`sb_secret_…`, `service_role` o la clave privada de una cuenta de servicio) se saltan las reglas, y rio las rechaza.

**Para conectar Supabase:** crea un proyecto en supabase.com. La dirección y la clave publishable (`sb_publishable_…`) están en la configuración de API del proyecto. En el SQL Editor, crea la tabla con sus reglas, para que cada persona llegue solo a sus propias filas:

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

**Para conectar Firebase:** crea un proyecto en console.firebase.google.com y agrega una app web: el `projectId` y la `apiKey` que muestra son los dos valores. En Authentication, activa el proveedor Email/Password. Crea una base Firestore y, en sus Rules, pon:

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

En Firestore una lista tiene que pedir solo lo que las reglas permiten, así que hace falta el `filter: {owner: me().id}`.

**Roles:** `me().role` viene de lo que solo tú puedes cambiar: `role` en el `app_metadata` del usuario en Supabase, o una custom claim llamada `role` en Firebase. Úsalo en `when` para ocultar pantallas, y en las reglas del servicio para proteger los datos de verdad.

Las apps completas son [`supabase.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/supabase.rio) y [`firebase.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/firebase.rio).

## api | API y tareas periódicas | Haz una API con rio y ejecuta tareas periódicas

Convierte una app en una API para otros programas, con rutas, claves y webhooks, y haz cosas cada cierto tiempo.

### Ser una API

Con `api` y un puerto debajo de `app`, la app responde a otros programas mientras está abierta. Cada `route` es una dirección:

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

- Los métodos son `GET`, `POST`, `PUT`, `PATCH` y `DELETE`. Una parte de la dirección que empieza con `:` es un nombre con lo que llegó ahí, siempre como texto.
- `request` tiene `method`, `path`, `query`, `headers` (nombres en minúsculas), `body` (JSON o un formulario, ya leído), `text` (el cuerpo como llegó) e `ip`.
- Lo que se devuelve va como JSON, y los registros van con todos sus campos. Un texto va como texto simple. Nada da 204. `reply(status, value, headers)` elige el estado. `stop "…"` responde 400 con el mensaje. Un problema en el código responde 500 sin detalles, que van a la consola.
- **Toda ruta necesita la clave de la app**, enviada como `Authorization: Bearer KEY` o `X-Api-Key: KEY`. La persona la ve y la renueva en Archivo, Clave de la API. Solo las rutas marcadas con `public` funcionan sin ella: úsalo para comprobar que funciona y para webhooks, y verifica su firma, como hace [`whatsapp.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/whatsapp.rio) con `hmac_sha256`.
- La API solo responde a esta computadora. `api: 8080 open to network` permite que otras computadoras de la misma red lleguen a ella, si la persona lo permite. Para internet, hace falta un túnel o un servidor delante, que también da el `https`.
- Una solicitud puede tener hasta 20 MB, y una dirección puede hacer 600 solicitudes por minuto.

### `every`: cada cierto tiempo

```text
every 30 minutes
  for b in bill where not paid and due_date == today
    show b.name + " is due today"
```

Las unidades son `seconds`, `minutes`, `hours` y `days`. Funciona mientras la app está abierta, con los mismos pasos que una acción.

`start` tiene pasos que se ejecutan una vez, cuando la app se abre, en cuanto la persona lo permitió:

```text
start
  load()
```

# Compartir

## export | Exportar: Windows, Linux, web | Exportar una app de rio a Windows, Linux o la web

Convierte una app en .exe, programa de Linux o sitio para Vercel, Netlify o GitHub Pages, y mira qué puede usar una app para la web.

En **Archivo**, **Exportar la app**, rio crea algo que se abre sin rio, para uno de tres lugares. Elige una imagen para el icono, o quédate con el de rio.

| Para | Qué recibes | Qué puede usar |
|---|---|---|
| Windows | Un `.exe` que se abre con doble clic | Todo |
| Linux | Un archivo que se abre en su propia ventana | Todo |
| Web | Un `index.html` con todo dentro. Con más de una pantalla, un `.zip` con una página para cada una | Todo, menos lo que vive en una computadora |

El código y los archivos que están a su lado van incluidos. Los datos, las contraseñas y las claves nunca. Al enviar un programa de Linux a alguien, ten en cuenta que la descarga puede perder el permiso de ejecución: en sus propiedades, permite ejecutarlo como programa.

**Para la web**, pon el `index.html`, o lo que hay dentro del `.zip`, en Vercel, Netlify, GitHub Pages o cualquier hosting. No hay nada que compilar ni servidor que mantener. La página funciona en el navegador de cada visitante, así que no puede tener tres cosas:

- **`data`**: lo que guarda vive en una computadora. En la web, cada visitante vería solo sus propios registros, y los perdería. Guárdalos en línea con [Firebase o Supabase](cloud): `cloud_list`, `cloud_add`, `cloud_change` y `cloud_delete`.
- **`secrets`**: quien abra la página podría leerlos. La clave de Firebase y Supabase es pública, así que puede estar en el código. Lo que protege los datos son las reglas del servicio.
- **`api` y `route`**: no hay un programa en marcha que responda.

`state`, `function`, `action`, `every`, `sign_up`, `sign_in`, las pantallas y todo el aspecto funcionan igual. Quien entra sigue conectado. Cada pantalla es una página con dirección, título y descripción propios, como `/plans/` para `screen "Plans"`, y los buscadores las encuentran todas. La primera pantalla es el inicio del sitio. Los enlaces directos, volver y recargar funcionan en cualquier hosting. `get` y `post` funcionan con servicios que aceptan peticiones de páginas web.

Una landing page no necesita nada de eso: solo pantallas. Mira [`cafe.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/cafe.rio), y [`launch.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/launch.rio), que guarda una lista de espera en Supabase.

## limits | Lo que ya viene listo, y límites | Lo que rio hace solo, y lo que no hace

El cifrado, las copias y las contraseñas ya vienen listos. Esto es lo que rio hace solo y lo que deja fuera.

### Lo que rio hace solo

No escribas código para esto. Ya está ahí, en el menú Archivo o detrás de todo:

- Los datos están cifrados y solo se abren en la computadora y para la persona que los creó. Las fotos y los archivos van dentro.
- Una copia de los datos se guarda y se restaura con una contraseña. La persona también puede poner una contraseña para abrir la app.
- La primera vez, la persona tiene que permitir las direcciones de `connects` y la `api`.
- Claro y oscuro, zoom, búsqueda en las listas, una pantalla de inicio para crear y abrir proyectos, un editor para el código, y la [exportación](export) a Windows, Linux y la web.

### Lo que rio no tiene

Juegos y dibujo, iniciar sesión con Google u otras cuentas, datos de internet que llegan solos, respuestas que llegan por partes, funcionar con la app cerrada, impresión, otros tipos de gráfico, enviar correos sin un servicio, leer archivos de la computadora que la persona no eligió, y ejecutar HTML o JavaScript. Si un pedido necesita algo de esto, haz lo más parecido que rio pueda y dile a la persona qué quedó fuera.

## check | Revisar el código | Revisar un archivo rio, con errores explicados

Un comando encuentra todos los errores de un archivo .rio, dice por qué y cómo corregirlos, y prueba cada pantalla y botón. Así una IA prueba su código.

La revisión encuentra todos los errores de una vez. De cada uno dice la línea, qué está mal, por qué, y cómo sería lo correcto. Cuando no hay ninguno, abre cada pantalla, vacía y con registros de ejemplo, y presiona cada botón una vez, para encontrar lo que solo falla al funcionar. No se envía ninguna solicitud a internet.

**Si eres una IA y puedes ejecutar comandos o código, revisa el archivo antes de entregarlo, y corrígelo hasta que diga que todo está bien.** Con Node, en cualquier lugar:

```sh
curl -sO https://gustavocoimbradev.github.io/rio/check.mjs
node check.mjs plants.rio
```

Es un solo archivo, con rio dentro y nada que instalar. `--json` responde con `{ok, problems, app, text}`, y cada problema tiene `line`, `message`, `why` y `example`. En JavaScript: `import { check } from "./check.mjs"`, y luego `await check(code)`.

En una computadora con rio instalado:

```powershell
& "$env:LOCALAPPDATA\Programs\rio\rio.exe" check plants.rio
```

Una IA que solo puede leer páginas no puede ejecutar la revisión. En ese caso, la persona ve las mismas explicaciones en rio, al lado del código.
