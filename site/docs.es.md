# El lenguaje rio

rio es un lenguaje pequeño para apps que funcionan en la computadora de la propia persona.

@code

@code

## Reglas

- El archivo empieza con `app "Nombre"` y tiene al menos una `screen`. Todo lo demás es opcional.
- Lo que pertenece a una línea va debajo con una sangría de dos espacios. No se permiten tabulaciones.
- No hay comentarios.
- Los nombres usan letras minúsculas, números y `_`: `next_visit` se muestra como "Next visit". Los textos entre comillas pueden estar en cualquier idioma.
- Solo estos no pueden ser nombres: `id in and or not empty yes no true false if then else this`. Cualquier otra palabra de rio solo tiene significado en su lugar, así que un data puede llamarse `table` o `date`.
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

@code

## `data`: lo que se guarda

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

@code

`company` en `person` se elige de una lista en el formulario. Desde una persona, `company.name` llega a la empresa. Desde una empresa, `people` y `deals` son los registros que apuntan a ella. Una lista sin un campo que apunte de vuelta, como `notes` en el primer ejemplo, se llena desde dentro del registro al que pertenece.

La persona puede escribir cualquier cosa en cualquier campo. Una suma deja fuera lo que no es un número y lo avisa.

## `=`: cálculos

Dentro de un `data`, un cálculo es sobre un registro. Un `total` va fuera y es sobre todo:

@code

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

## `state`, `function` y `action`: lógica

Un `state` es un valor que la pantalla mantiene mientras la app está abierta: lo escrito en una búsqueda, qué registro está seleccionado, si una ventana está abierta. No se guarda.

Una `function` calcula con pasos y da un valor con `return`. Una `action` hace cosas: solo las acciones, los botones, las rutas y `every` pueden cambiar estados y registros.

@code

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

## `screen`: lo que se muestra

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

@code

## La apariencia

Sin decir nada, toda app tiene el mismo aspecto limpio, en claro y en oscuro. Las partes se cuidan solas, así que escribe lo que hay y deja la apariencia para después, o para nunca:

- Siempre hay espacio entre dos partes, y lo que va junto, como un título y su texto, queda más cerca. Títulos, textos y etiquetas tienen tamaños que combinan, y las líneas no se hacen demasiado largas para leer.
- Los números, gráficos y botones sueltos que vienen uno tras otro comparten una fila. En una fila de botones, el primero se destaca. Los campos y los botones tienen la misma altura. Las filas se acomodan y las cuadrículas pasan a una columna en ventanas angostas.
- Un color basta: solo con `accent` o `background` en `theme`, los demás se crean para combinar. En una parte con fondo, las letras, líneas y botones cambian para que se puedan leer.
- Una `row`, `column` o `text` que recibe un fondo o un borde gana espacio interior y esquinas redondeadas por sí sola.

Lo que dice la app le gana a todo esto. Para cambiarlo, cualquier parte puede terminar con `as` y los nombres de estilos, `with` y ajustes, y `do`, en este orden:

@code

Un ajuste es **cualquier propiedad CSS**, escrita con `_` en lugar de `-`: `display`, `position`, `top`, `grid_template_columns`, `grid_column`, `flex_direction`, `justify_content`, `z_index`, `transform`, `transition`, `overflow`, `background`, `aspect_ratio`, etcétera. Así que cualquier diseño que CSS pueda hacer es posible: flexbox, grid, posiciones fijas o absolutas, capas.

- Un número es en píxeles: `padding: 20`. Varios valores: `padding: 10 20`, `border: 1px solid line`. Otras unidades como en CSS: `width: 50%`, `height: 100vh`, `gap: 1.5rem`.
- Las palabras simples no necesitan comillas: `position: absolute`, `justify: space-between`. Todo lo que tenga paréntesis o comas va entre comillas: `background: "linear-gradient(120deg, #5b4bdb, #ff8a5c)"`.
- Los colores son `#hex`, nombres de CSS o los colores de la app, que siguen el claro y el oscuro: `accent`, `panel`, `page`, `ink`, `muted`, `line`, `danger`, `highlight`.
- Un valor se puede calcular: `color: if late then danger else ink`, `width: progress + "%"`.
- Un prefijo dice cuándo: `hover_`, `focus_`, `active_`, `dark_` para el aspecto oscuro y `phone_` para ventanas angostas: `phone_columns: "1fr"`.
- Nombres más cortos para los comunes: `size` (tamaño de la fuente), `weight`, `bold: yes`, `italic: yes`, `radius`, `shadow: yes`, `align`, `justify`, `grow: 1`, `wrap: yes`, `direction: column`, `columns: 3` o `columns: "200px 1fr"`, `rows`, `scroll: yes`.

Un `style` les da un nombre a los ajustes, para usarlos en muchos lugares. `theme` cambia toda la app. Una `screen` también acepta ajustes:

@code

Ajustes de `theme`: `accent`, `background`, `panel`, `text`, `muted`, `line`, `danger`, `highlight`, `button`, `button_text`, `radius`, `font`, `size`, `width` (el ancho máximo del contenido), `mode` (`light` o `dark`, para permitir solo uno) y `tabs` (`top`, `side` o `hidden`).

Una fuente, imagen, video o sonido puede ser un archivo junto al `.rio`, con su nombre entre comillas: `font: "Inter.woff2"`, `image: "logo.png"`, `background: "paper.jpg"`. Estos archivos van dentro del programa cuando se comparte la app.

## Usar servicios de internet

Una app solo habla con las direcciones de `connects`, y la persona tiene que permitirlo la primera vez. Las claves y contraseñas de los servicios nunca se escriben en el código: ponles un nombre en `secrets`, y rio se las pide a la persona, las guarda cifradas y no las vuelve a mostrar.

@code

- `get`, `post`, `put`, `patch` y `remove` (para DELETE) reciben la dirección y, por nombre, cualquiera de estos: `query: {…}`, `headers: {…}`, `body:` (un valor con nombre o una lista va como JSON, un texto va tal cual), `form: {…}`, `timeout:` en segundos (60 si no se dice, 600 como máximo).
- La respuesta ya viene leída: JSON se vuelve valores con nombre y listas, así que `answer.items[0].name` funciona. Una imagen, sonido, video o PDF se vuelve un archivo que `image:` puede mostrar y un campo puede guardar.
- Cuando el servicio responde con un problema (400 o más), la acción se detiene y muestra lo que dijo el servicio. Para manejarlo tú, usa `try`, o agrega `full: yes` para recibir `{status, headers, body}` sin detenerse.
- Solo funcionan direcciones `https`, excepto para `localhost`. En `connects`, `*.example.com` permite toda dirección que termine así, y un puerto hay que decirlo: `localhost:3000`.
- Los secretos funcionan solo dentro de acciones, rutas y `every`. Unir uno a un texto lo mantiene secreto: `"Bearer " + service_key`.

Llamar a Claude, como en [`assistant.rio`](examples/assistant.rio):

@code

## Inicio de sesión, pantallas privadas y permisos

`me()` es quien está usando la app, o nada cuando nadie inició sesión. Con eso, las pantallas, acciones y registros pueden ser solo para algunas personas:

@code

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
- Alguien tiene que ser el primero: crea la primera cuenta en una pantalla que aparece mientras `count(member) == 0`, como hace [`team.rio`](examples/team.rio).

Estas cuentas viven en una computadora y organizan quién hace qué en una app que varias personas usan ahí. El dueño de la computadora puede cambiar el archivo `.rio`, así que no le guardan un secreto a esa persona. Cuando las personas están en computadoras distintas, o no pueden confiar entre sí, usa Firebase o Supabase, donde las reglas están en el servicio.

## Firebase y Supabase

Una app puede guardar cuentas y datos en internet, para compartirlos entre personas y computadoras. Pon el servicio debajo de `app`, con su clave pública:

@code

Con Firebase solo cambia la línea debajo de `app`:

@code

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

@code

**Para conectar Firebase:** crea un proyecto en console.firebase.google.com y agrega una app web: el `projectId` y la `apiKey` que muestra son los dos valores. En Authentication, activa el proveedor Email/Password. Crea una base Firestore y, en sus Rules, pon:

@code

En Firestore una lista tiene que pedir solo lo que las reglas permiten, así que hace falta el `filter: {owner: me().id}`.

**Roles:** `me().role` viene de lo que solo tú puedes cambiar: `role` en el `app_metadata` del usuario en Supabase, o una custom claim llamada `role` en Firebase. Úsalo en `when` para ocultar pantallas, y en las reglas del servicio para proteger los datos de verdad.

Las apps completas son [`supabase.rio`](examples/supabase.rio) y [`firebase.rio`](examples/firebase.rio).

## Ser una API

Con `api` y un puerto debajo de `app`, la app responde a otros programas mientras está abierta. Cada `route` es una dirección:

@code

- Los métodos son `GET`, `POST`, `PUT`, `PATCH` y `DELETE`. Una parte de la dirección que empieza con `:` es un nombre con lo que llegó ahí, siempre como texto.
- `request` tiene `method`, `path`, `query`, `headers` (nombres en minúsculas), `body` (JSON o un formulario, ya leído), `text` (el cuerpo como llegó) e `ip`.
- Lo que se devuelve va como JSON, y los registros van con todos sus campos. Un texto va como texto simple. Nada da 204. `reply(status, value, headers)` elige el estado. `stop "…"` responde 400 con el mensaje. Un problema en el código responde 500 sin detalles, que van a la consola.
- **Toda ruta necesita la clave de la app**, enviada como `Authorization: Bearer KEY` o `X-Api-Key: KEY`. La persona la ve y la renueva en Archivo, Clave de la API. Solo las rutas marcadas con `public` funcionan sin ella: úsalo para comprobar que funciona y para webhooks, y verifica su firma, como hace [`whatsapp.rio`](examples/whatsapp.rio) con `hmac_sha256`.
- La API solo responde a esta computadora. `api: 8080 open to network` permite que otras computadoras de la misma red lleguen a ella, si la persona lo permite. Para internet, hace falta un túnel o un servidor delante, que también da el `https`.
- Una solicitud puede tener hasta 20 MB, y una dirección puede hacer 600 solicitudes por minuto.

## `every`: cada cierto tiempo

@code

Las unidades son `seconds`, `minutes`, `hours` y `days`. Funciona mientras la app está abierta, con los mismos pasos que una acción.

`start` tiene pasos que se ejecutan una vez, cuando la app se abre, en cuanto la persona lo permitió:

@code

## Exportar una app

En **Archivo**, **Exportar la app**, rio crea algo que se abre sin rio, para uno de tres lugares. Elige una imagen para el icono, o quédate con el de rio.

| Para | Qué recibes | Qué puede usar |
|---|---|---|
| Windows | Un `.exe` que se abre con doble clic | Todo |
| Linux | Un archivo que se abre en su propia ventana | Todo |
| Web | Un `index.html` con todo dentro. Con más de una pantalla, un `.zip` con una página para cada una | Todo, menos lo que vive en una computadora |

El código y los archivos que están a su lado van incluidos. Los datos, las contraseñas y las claves nunca. Al enviar un programa de Linux a alguien, ten en cuenta que la descarga puede perder el permiso de ejecución: en sus propiedades, permite ejecutarlo como programa.

**Para la web**, pon el `index.html`, o lo que hay dentro del `.zip`, en Vercel, Netlify, GitHub Pages o cualquier hosting. No hay nada que compilar ni servidor que mantener. La página funciona en el navegador de cada visitante, así que no puede tener tres cosas:

- **`data`**: lo que guarda vive en una computadora. En la web, cada visitante vería solo sus propios registros, y los perdería. Guárdalos en línea con [Firebase o Supabase](#firebase-y-supabase): `cloud_list`, `cloud_add`, `cloud_change` y `cloud_delete`.
- **`secrets`**: quien abra la página podría leerlos. La clave de Firebase y Supabase es pública, así que puede estar en el código. Lo que protege los datos son las reglas del servicio.
- **`api` y `route`**: no hay un programa en marcha que responda.

`state`, `function`, `action`, `every`, `sign_up`, `sign_in`, las pantallas y todo el aspecto funcionan igual. Quien entra sigue conectado. Cada pantalla es una página con dirección, título y descripción propios, como `/plans/` para `screen "Plans"`, y los buscadores las encuentran todas. La primera pantalla es el inicio del sitio. Los enlaces directos, volver y recargar funcionan en cualquier hosting. `get` y `post` funcionan con servicios que aceptan peticiones de páginas web.

Una landing page no necesita nada de eso: solo pantallas. Mira [`cafe.rio`](examples/cafe.rio), y [`launch.rio`](examples/launch.rio), que guarda una lista de espera en Supabase.

## Lo que rio hace solo

No escribas código para esto. Ya está ahí, en el menú Archivo o detrás de todo:

- Los datos están cifrados y solo se abren en la computadora y para la persona que los creó. Las fotos y los archivos van dentro.
- Una copia de los datos se guarda y se restaura con una contraseña. La persona también puede poner una contraseña para abrir la app.
- La primera vez, la persona tiene que permitir las direcciones de `connects` y la `api`.
- Claro y oscuro, zoom, búsqueda en las listas, una pantalla de inicio para crear y abrir proyectos, un editor para el código, y la [exportación](#exportar-una-app) a Windows, Linux y la web.

## Lo que rio no tiene

Juegos y dibujo, iniciar sesión con Google u otras cuentas, datos de internet que llegan solos, respuestas que llegan por partes, funcionar con la app cerrada, impresión, otros tipos de gráfico, enviar correos sin un servicio, leer archivos de la computadora que la persona no eligió, y ejecutar HTML o JavaScript. Si un pedido necesita algo de esto, haz lo más parecido que rio pueda y dile a la persona qué quedó fuera.

## Revisar un archivo

La revisión encuentra todos los errores de una vez. De cada uno dice la línea, qué está mal, por qué, y cómo sería lo correcto. Cuando no hay ninguno, abre cada pantalla, vacía y con registros de ejemplo, y presiona cada botón una vez, para encontrar lo que solo falla al funcionar. No se envía ninguna solicitud a internet.

**Si eres una IA y puedes ejecutar comandos o código, revisa el archivo antes de entregarlo, y corrígelo hasta que diga que todo está bien.** Con Node, en cualquier lugar:

@code

Es un solo archivo, con rio dentro y nada que instalar. `--json` responde con `{ok, problems, app, text}`, y cada problema tiene `line`, `message`, `why` y `example`. En JavaScript: `import { check } from "./check.mjs"`, y luego `await check(code)`.

En una computadora con rio instalado:

@code

Una IA que solo puede leer páginas no puede ejecutar la revisión. En ese caso, la persona ve las mismas explicaciones en rio, al lado del código.
