# Inicio

##  | Empezar | Empezar con rio: haz tu primera app con IA

Una app es un archivo `.rio`. Una IA lo escribe, tú lo abres, y funciona en su propia ventana.

### 1. Instala rio

**Windows 10 u 11:** [descarga el instalador]({SETUP}) y haz clic en **Instalar**. O pega esto en PowerShell:

@code

**Linux:** pega esto en la terminal:

@code

Windows puede mostrar un aviso, porque rio aún no tiene firma digital. Para probarlo antes, usa el [playground](playground).

### 2. Pídesela a una IA

Envía esto a Claude, ChatGPT, Gemini u otra IA. El enlace le enseña todo el lenguaje.

```text
{HOME}llms-full.txt

Haz una app en rio para cuidar mis plantas: cuándo regué cada una y cuáles tienen sed hoy.
```

### 3. Abre la app

En rio, haz clic en **Nuevo proyecto**, abre la pestaña **Código**, pega el código y haz clic en **Guardar**. O guárdalo como `plantas.rio` y haz doble clic.

### Sin código

La pestaña **Editor** hace una app con el ratón. A la izquierda está todo lo que se puede poner: arrástralo a la app o haz clic. Haz clic en una parte de la app para cambiar lo que dice, lo que hace al pulsarla y su aspecto. **Pantallas**, **Datos** y **Acciones** también están a la izquierda. El Editor escribe el mismo archivo `.rio`, y la pestaña **Código** lo muestra.

### Una app completa

Esta guarda gastos, los suma, muestra un gráfico y cambia los registros. Ábrela en el playground y cambia lo que quieras.

```text
app "Mi Dinero"
  currency: EUR

memory
  list gasto
    descripcion
    valor: money
    dia: date
    tipo: "Casa" "Comida" "Ocio"
    pagado: yes or no

  total total_gastado = sum(gasto.valor)
  total por_pagar = sum(gasto.valor where not pagado)
  temporary busqueda = ""

display
  screen "Inicio"
    title: "Mi Dinero"
    row
      number: "Total gastado" total_gastado as destacado
      number: "Por pagar" por_pagar
    chart: sum(gasto.valor) by tipo

  screen "Gastos"
    row
      field: busqueda "Buscar"
      button: "Limpiar" do limpiar()
      button: "Pagar todo" do pagar_todo()
    table: gasto where contains(descripcion, busqueda)
      show: descripcion valor dia tipo pagado
      sort: dia down

logic
  action limpiar()
    busqueda = ""

  action pagar_todo()
    for each item in gasto where not pagado
      item.pagado = yes
    show "¡Todo pagado!"

design
  app
    accent: #5b4bdb

  button
    round: 20

  destacado
    space_inside: 24
    background: panel
```

| Bloque | En esta app |
|---|---|
| [`memory`](data) | Los gastos, los dos [totales](calculations) y lo que se escribe en la búsqueda |
| [`display`](screens) | Dos pantallas: una con los números y el gráfico, otra con la tabla |
| [`logic`](logic) | Lo que hacen los dos botones |
| [`design`](styling) | El color principal, los botones redondeados y el aspecto de `destacado` |

Los formularios para agregar y editar, las pestañas y el cifrado vienen solos.

## structure | Estructura del archivo | Sintaxis de rio: la estructura de un archivo .rio

Un archivo está hecho de bloques. Solo `app` y una `screen` son obligatorios.

@code

### Bloques

Una app tiene hasta cuatro bloques, y cada cosa tiene su lugar:

| Bloque | Qué va en él |
|---|---|
| `app "Nombre"` | El nombre y los ajustes de la app |
| `memory` | Lo que la app guarda |
| `display` | Las pantallas |
| `logic` | Lo que la app hace |
| `design` | La apariencia. Mira [Apariencia](styling) |

Dentro de `memory`:

| Escribe | Qué es |
|---|---|
| `list client` | Registros que quedan guardados. Mira [Listas y campos](data) |
| `total sold = ...` | Un cálculo sobre todo. Mira [Cálculos](calculations) |
| `temporary search = ""` | Un valor que dura solo mientras la app está abierta. Mira [Lógica](logic) |

Dentro de `display`, cada `screen "Nombre"` es una pestaña. Mira [Pantallas](screens).

Dentro de `logic`:

| Escribe | Qué es |
|---|---|
| `action name(a)` | Pasos que cambian algo |
| `formula name(a)` | Pasos que dan un valor |
| `every 10 minutes`, `start` | Pasos que se ejecutan solos. Mira [Tareas automáticas](timers) |
| `route GET /path` | Una dirección de la API de la propia app. Mira [API](api) |

### Escritura

- La sangría es de dos espacios. No hay tabulaciones ni comentarios.
- El orden de los bloques no importa.
- Una cosa en cada línea. Lo que pertenece a una línea va debajo de ella, con dos espacios más.
- Los nombres usan letras minúsculas, números y `_`. `next_visit` aparece como "Next visit".
- Los textos van entre comillas, dobles o simples: `"Hola"`, `'Hola'`. Usa `\n` para una línea nueva, y `"""` alrededor de un texto de varias líneas.
- Dentro de paréntesis o corchetes, una línea larga puede cortarse después de una coma.
- Estos no pueden ser nombres: `id in and or not empty yes no true false if then else this`.

### Ajustes de la app

| Ajuste | Qué hace |
|---|---|
| `currency: MXN` | Muestra el dinero en esta moneda |
| `connects: api.example.com` | Direcciones con las que la app puede hablar. Mira [Servicios en línea](services) |
| `secrets: service_key` | Claves que rio pide a la persona |
| `database: firebase` | Guarda los registros de `list` en Firebase. Mira [Base de datos](database) |
| `firebase:` | Cuentas y datos en internet. Mira [Firebase](firebase) |
| `api: 8080` | Activa la [API](api) de la propia app |

# Datos

## data | Listas y campos | Listas en rio: registros y campos

Una `list` guarda registros de un tipo. Escribe un campo en cada línea, y rio crea los formularios para añadir, editar y eliminar.

@code

Ponle el nombre en singular. El primer campo es el título del registro.

### Tipos

No hay nada que declarar. rio descubre el tipo por el uso y por el nombre, en inglés:

| Tipo | Cómo lo sabe rio |
|---|---|
| Texto corto | Cualquier otro campo |
| Texto largo | Termina en `text`, `description`, `details` o `comments` |
| Número | Se suma, multiplica, divide o compara con un número |
| Dinero | Un número llamado `price`, `value`, `amount`, `cost`, `salary`, `budget`, `fee` o `balance`, con `currency` en la app |
| Fecha | Termina en `date`, `birthday` o `deadline`, o se compara con una fecha. `date` solo empieza con hoy |
| Opción | Tiene opciones, entre comillas: `stage: "Lead" "Won"`. La primera es la inicial |
| Casilla | Sus opciones son `yes or no` |
| Teléfono, email | Termina en `phone`, `mobile`, `whatsapp` o `email` |
| Imagen, video, sonido, archivo | Termina en `photo`, `image`, `picture`, `logo`, `video`, `audio`, `file`, `attachment` o `document` |
| Otro registro | Tiene el nombre de otra lista. Mira [Enlaces](links) |

### Elige el tipo tú

Escríbelo después del nombre: `weight: number`.

Los tipos son `text`, `long_text`, `number`, `money`, `date`, `phone`, `email`, `password`, `image`, `video`, `audio` y `file`.

## links | Enlaces entre registros | Enlaces entre registros en rio

Un campo con el nombre de otra lista apunta a uno de sus registros. En plural, es una lista.

@code

| Escribe | Qué es |
|---|---|
| `company` | Una empresa, elegida de una lista en el formulario |
| `people` | Todas las personas que apuntan a esta empresa |
| `seller: one person` | Una persona, en un campo con otro nombre |
| `staff: many person` | Varias personas, en un campo con otro nombre |

### Leer un enlace

- Desde una persona, `company.name` es el nombre de la empresa.
- Desde una empresa, `count(people)` es cuántas personas tiene.

Una lista también funciona sola, sin un campo que apunte de vuelta. Se llena dentro de su propio registro.

## calculations | Cálculos | Cálculos en rio: fórmulas, totales y filtros

Usa `=` dentro de una lista para cada registro, y `total` para todos ellos.

@code

### Operadores

| Para | Escribe |
|---|---|
| Cuentas | `+ - * / %` y paréntesis |
| Comparar | `is`, `is not`, `< > <= >=` |
| Combinar | `and`, `or`, `not` |
| Uno entre varios | `stage in ("Lead", "Won")` |
| Elegir | `if late then "Tarde" else "A tiempo"` |
| Unir textos | `"Hola " + name` |
| Fechas | `today`, `now`, `today - 14 days`. Una fecha menos otra da días |
| Nada | `empty`. `not phone` pregunta si está vacío |

Las opciones siempre van entre comillas: `stage is "In progress"`.

### Sumar varios registros

| Escribe | Qué da |
|---|---|
| `count(client)` | Cuántos son |
| `sum(client.value)` | La suma de un campo |
| `average`, `min`, `max` | El promedio, el menor y el mayor |
| `first(note.date)`, `last(note.date)` | La más antigua y la más nueva |

Dentro de `list client`, `count(notes)` cuenta solo las notas de ese cliente.

### Filtrar y ordenar

| Escribe | Qué hace |
|---|---|
| `client where stage is "Won"` | Solo algunos registros |
| `client sort name` | En orden. `sort value down` empieza por el mayor |
| `client limit 10` | Solo los primeros |

Pueden ir juntos: `client where open sort value down limit 5`.

### Valores vacíos

- En una suma cuentan como 0. En una multiplicación, el resultado queda vacío.
- Una comparación con `<` o `>` es falsa.

## functions | Funciones | Todas las funciones de rio

Todas las funciones de rio, listas para usar en cualquier cálculo o acción.

### Números

| Función | Qué da |
|---|---|
| `round(x)`, `round(x, 2)` | Redondeado |
| `floor(x)`, `ceil(x)` | Redondeado hacia abajo, o hacia arriba |
| `abs(x)`, `sqrt(x)`, `power(x, y)` | Sin el signo, raíz cuadrada, potencia |
| `min(a, b)`, `max(a, b)` | El menor, o el mayor |
| `random()`, `random(6)` | De 0 a 1, o de 1 a 6 |
| `number("12,50")` | Un texto como número |
| `money(x)`, `format(x, 2)` | Un texto con la moneda, o con 2 decimales |

### Textos

| Función | Qué da |
|---|---|
| `upper(x)`, `lower(x)`, `trim(x)` | En mayúsculas, en minúsculas, sin espacios alrededor |
| `length(x)` | Cuántas letras |
| `contains(x, "a")`, `starts_with`, `ends_with` | `yes` o `no` |
| `replace(x, "a", "b")` | Con `a` cambiado por `b` |
| `slice(x, 0, 10)` | Las 10 primeras letras |
| `split(x, ",")`, `join(list, ", ")` | Un texto en lista, y de vuelta |
| `text(x)` | Cualquier cosa como texto |

### Fechas

| Función | Qué da |
|---|---|
| `day(x)`, `month(x)`, `year(x)` | `month` es como `2027-01`, así que `month(date) is month(today)` es este mes |
| `weekday(x)` | Como `monday` |
| `minutes_between(a, b)` | Los minutos de una a la otra |
| `format(now, "DD/MM/YYYY HH:mm")` | Escrita a tu manera |
| `date("2027-01-31")` | Un texto como fecha |

### Listas y valores con nombre

| Escribe | Qué da |
|---|---|
| `[1, 2, 3]` | Una lista. `list[0]` es el primero y `list[-1]` el último |
| `{name: "Ana", age: 30}` | Valores con nombre, que se leen con `x.name` |
| `length(x)`, `reverse(x)`, `unique(x)` | Cuántos son, al revés, sin repetir |
| `append(list, x)`, `slice(list, 0, 3)` | Con un elemento más, o un trozo |
| `range(5)`, `range(0, 10, 2)` | De 1 a 5, o de 0 a 10 de 2 en 2 |
| `keys(x)`, `values(x)` | Los nombres, y los valores |
| `find(client, 12)` | El registro con este `id` |

### Formatos y seguridad

| Función | Qué hace |
|---|---|
| `json(x)`, `parse_json(x)` | Escribe y lee JSON |
| `csv(list)`, `parse_csv(x)` | Escribe y lee CSV |
| `url_encode(x)`, `base64(x)`, `from_base64(x)` | Códigos para direcciones y servicios |
| `hash_password(x)`, `check_password(x, hash)` | Guarda y comprueba una contraseña |
| `sha256(x)`, `hmac_sha256(key, x)`, `uuid()` | Firmas, y un código único |

# Pantallas

## screens | Pantallas y partes | Pantallas en rio: textos, diseño y condiciones

Cada `screen`, dentro de `display`, es una pestaña de la app. Lo que escribes en ella aparece de arriba abajo.

@code

`screen "Detalles" hidden` no tiene pestaña. Ábrela con `go "Detalles"`.

### Mostrar

| Parte | Qué muestra |
|---|---|
| `title:`, `subtitle:`, `text:` | Un texto o un cálculo |
| `number: "Abiertas" count(task)` | Un valor en letras grandes |
| `image: "logo.png"`, `video:`, `audio:` | Un archivo junto al `.rio`, un campo o una dirección `https` |
| `markdown: value` | Un texto más largo con títulos, listas, tablas, **negrita** y enlaces |
| `code: value` | Un texto tal como es |
| `link: "Sitio" to "https://..."` | Un enlace a una dirección o a una pantalla |
| `button: "Guardar" do save()` | Ejecuta una [acción](logic) |

Para registros, mira [Listas y gráficos](lists). Para escribir y elegir, mira [Formularios y campos](inputs).

### Organizar

| Parte | Qué hace |
|---|---|
| `row`, `column` | Uno al lado del otro, o apilado |
| `box` | Una tarjeta |
| `grid: 3` | Columnas |
| `divider`, `space` | Una línea, o un espacio vacío que empuja el resto hasta el final |

Lo que va dentro lleva sangría debajo.

### Repetir y ocultar

| Parte | Qué hace |
|---|---|
| `for each c in client` | Repite para cada registro |
| `if`, `else if`, `else` | Muestra solo en algunos casos |

En cualquier parte se puede hacer clic: `box do choose(c)`.

## lists | Listas y gráficos | Tablas, tableros, calendarios y gráficos en rio

Cada una ya tiene el botón para añadir, y abre el registro con un clic.

@code

### Tipos

| Parte | Qué muestra |
|---|---|
| `table: client` | Filas |
| `cards: note` | Tarjetas |
| `board: deal by stage` | Columnas para arrastrar, una para cada opción |
| `calendar: bill by due_date` | Un mes |
| `chart: sum(bill.amount) by category` | Una barra para cada grupo. Puede ser `by month(date)` |

`where` filtra: `table: bill where not paid`.

### Líneas que van dentro

| Línea | Qué hace |
|---|---|
| `show: name phone` | Los campos que aparecen. El primero es el título |
| `sort: due_date` | Ordena. `sort: amount down` empieza por el mayor |
| `search: name phone` | Un buscador. Para `table` y `cards` |
| `highlight: late` | Marca algunos registros. Para `table` y `cards` |
| `click: choose` | Ejecuta una acción en vez de abrir el registro |

`table` y `cards` también muestran la respuesta de un servicio: `table: answer.items`.

## inputs | Formularios y campos | Formularios, campos y ventanas en rio

`form` añade o edita un registro. Los demás campos llenan un valor [`temporary`](logic).

@code

| Parte | Qué hace |
|---|---|
| `form: client` | Añade un registro. `form: chosen` edita uno |
| `field: search "Buscar"` | Una línea. El texto es la pista |
| `long field: draft "Mensaje"` | Varias líneas |
| `checkbox: only_open "Solo abiertas"` | `yes` o `no` |
| `choice: city from ["Rio", "Lisboa"]` | Uno de una lista. O de los registros: `from client` |
| `upload: document` | Un archivo. `read_file(document)` da su texto |
| `popup: adding "Nuevo"` | Una ventana sobre la pantalla, abierta mientras el valor es `yes` |

### Hacer algo cuando cambia

Añade `do`: `field: question do ask()` se ejecuta con Enter. Los demás se ejecutan cuando cambian.

## styling | Apariencia | Apariencia en rio: design y cualquier CSS

Toda app ya se ve bien, en claro y en oscuro. Para cambiar algo, escríbelo en `design`. Las pantallas solo dicen qué hay.

@code

| En `design` | Qué cambia |
|---|---|
| `app` | Los colores y las letras de toda la app. Mira [Temas](themes) |
| El nombre de una parte, como `button` o `title` | Todas las partes de ese tipo |
| Un nombre tuyo, como `card` | Solo las partes que lo piden, con `as` |

| En la pantalla | Qué hace |
|---|---|
| `box as card` | Se ve como `card` |
| `box as card big` | Usa los dos |
| `box as card if chosen` | Solo en algunos casos. Puede tener un `else`: `as card if chosen else plain` |

Cuando hay un `do`, va al final: `box as card do choose(c)`.

### Ajustes

**Cualquier propiedad CSS funciona**, con `_` en lugar de `-`: `z_index`, `grid_column`, `aspect_ratio`.

| Nombre corto | Qué es |
|---|---|
| `size`, `weight`, `bold`, `italic` | Las letras |
| `align`, `justify`, `direction`, `wrap`, `grow` | La posición |
| `columns`, `rows`, `gap` | La cuadrícula |
| `space_inside`, `space_outside` | El espacio alrededor de lo que hay en la parte, y alrededor de la parte |
| `round`, `shadow`, `scroll` | Esquinas redondas, sombra, desplazamiento |

### Valores

- Los números son píxeles: `space_inside: 10 20`. Otras unidades también funcionan: `width: 50%`.
- Con paréntesis o comas, usa comillas: `"linear-gradient(120deg, #5b4bdb, #ff8a5c)"`.
- Los valores se pueden calcular: `color: if late then danger else ink`.
- Estos colores siguen el claro y el oscuro: `accent`, `panel`, `page`, `ink`, `muted`, `line`, `danger`, `highlight`.

### Solo a veces

Dentro de un nombre, estos tienen los ajustes que solo valen a veces:

| Escribe | Cuándo |
|---|---|
| `hover`, `focus`, `active` | Con el ratón encima, elegido, pulsado |
| `dark` | En el aspecto oscuro |
| `phone` | En ventanas estrechas |
| `if`, `else` | Cuando algo es verdadero |

### Con valores

Un nombre puede recibir valores, para verse distinto en cada lugar:

@code

## themes | Temas | Temas en rio: colores, fuentes y pestañas de una app

El `app` dentro de `design` cambia toda la app. Un color basta: rio hace que los demás combinen.

@code

| Ajuste | Qué cambia |
|---|---|
| `accent`, `background`, `panel` | Los colores principales |
| `text`, `muted`, `line` | Letras, letras suaves y líneas |
| `danger`, `highlight` | Problemas y registros marcados |
| `button`, `button_text` | El botón principal |
| `font`, `size` | Las letras |
| `round` | Esquinas redondas |
| `width` | El ancho máximo del contenido |
| `mode` | `light` o `dark`, para permitir solo uno |
| `tabs` | `top`, `side` o `hidden` |

Una fuente puede ser un archivo junto al `.rio`: `font: "Inter.woff2"`.

# Lógica

## logic | Acciones y fórmulas | Lógica en rio: acciones, fórmulas y valores temporales

Un `temporary` recuerda, una `formula` calcula y una `action` cambia cosas.

@code

Un `temporary` no se guarda: empieza de nuevo cuando la app se abre.

### Cambiar

| Paso | Qué hace |
|---|---|
| `message = "Hola"` | Cambia un valor temporal, o da nombre a uno nuevo. `+= -= *= /=` también funcionan |
| `item.stock = 5` | Cambia un campo de un registro |
| `add sale(quantity: 2)` | Crea un registro |
| `delete item` | Elimina un registro, o todos los de una lista |

### Decidir y repetir

| Paso | Qué hace |
|---|---|
| `if`, `else if`, `else` | Solo en algunos casos |
| `for each item in list` | Para cada elemento |
| `while x > 0` | Mientras sea verdadero |
| `break`, `continue` | Sale de la repetición, o pasa a la siguiente vuelta |
| `result value` | Termina, y da el valor |

### Avisar a la persona

| Paso | Qué hace |
|---|---|
| `show "Guardado"` | Un mensaje corto |
| `stop "Escribe el nombre."` | Se detiene, con un problema |
| `go "Clientes"` | Abre una pantalla |
| `open client`, `open new client(name: "Ana")` | Abre el formulario de un registro, o de uno nuevo |
| `copy(text)` | Copia un texto |
| `save_file("lista.csv", text)` | Guarda un archivo |

### Cuando algo sale mal

| Paso | Qué hace |
|---|---|
| `try` y `otherwise problem` | Ejecuta otros pasos si los primeros fallan. `problem` es el mensaje |
| `log value` | Escribe una nota debajo del código |
| `wait(2)` | Espera 2 segundos |

## timers | Tareas automáticas | Tareas automáticas en rio: pasos que se ejecutan solos

`every` se ejecuta cada cierto tiempo, y `start` una vez, cuando la app se abre.

@code

Las unidades son `seconds`, `minutes`, `hours` y `days`. Solo se ejecutan mientras la app está abierta.

# Personas e internet

## accounts | Inicio de sesión y permisos | Inicio de sesión, pantallas privadas y permisos en rio

Para una app que varias personas usan en la misma computadora. `me()` es quien inició sesión.

@code

| Escribe | Qué hace |
|---|---|
| `sign_in(person)`, `sign_out()` | Cambia quién es `me()` |
| `password: password` | Una contraseña, guardada codificada y nunca mostrada |
| `check_password(typed, person.password)` | Si es correcta |
| `screen "Members" when ...` | La pantalla solo existe para algunas personas |
| `action clean() when ...` | La acción solo funciona para algunas personas |
| `allow see, add, change, delete: ...` | Quién puede hacer cada cosa con los registros |

Lo que no tiene `allow` está permitido a todos.

**Esto no es un candado contra el dueño de la computadora,** que puede cambiar el archivo `.rio`. Para personas en computadoras distintas, usa [Firebase](firebase).

Un ejemplo completo: [`team.rio`](examples/team.rio).

## database | Base de datos | La base de datos de una app rio: local o Firebase

Los registros viven en una base cifrada en la computadora. Una línea debajo de `app` guarda todo en Firebase, y el resto del código sigue igual.

@code

### Qué cambia

- rio muestra su propia pantalla de inicio de sesión, con email y contraseña.
- Cada cuenta ve sus propios registros, en cualquier computadora.
- La app necesita internet, y se puede [exportar para la web](export).
- rio pregunta antes de enviar los registros que estaban en esta computadora. También se quedan en ella.

Para compartir los mismos registros, usa la misma cuenta. Para registros de personas distintas, usa [`cloud_list`](firebase).

### Configurarla una vez

1. Crea un proyecto en console.firebase.google.com y añade una app web.
2. Copia su `projectId` y su `apiKey` en la línea. La clave es pública.
3. En Authentication, activa Email/Password.
4. Crea una base Firestore, y pon esto en sus Rules:

@code

Estas reglas dejan que cada persona alcance solo lo suyo. Las reglas nuevas pueden tardar unos minutos en funcionar. Usa un proyecto para cada app. Los archivos pueden tener hasta 10 MB.

## firebase | Firebase | Conectar una app rio a Firebase

Cuentas y datos en internet, compartidos entre personas y computadoras.

@code

### Cuentas

| Escribe | Qué hace |
|---|---|
| `sign_up(email, password)` | Crea una cuenta e inicia sesión |
| `sign_in(email, password)`, `sign_out()` | La sesión sigue abierta la próxima vez |
| `reset_password(email)` | Envía un email para elegir otra contraseña |
| `me()` | Tiene `id`, `email` y `role` |

### Los datos

| Escribe | Qué hace |
|---|---|
| `cloud_list("tasks", filter: {done: no}, sort: "title", limit: 50)` | Las filas. Solo el nombre es obligatorio |
| `cloud_get("tasks", id)` | Una fila |
| `cloud_add("tasks", {title: "Hola"})` | Crea |
| `cloud_change("tasks", id, {done: yes})` | Cambia |
| `cloud_delete("tasks", id)` | Elimina |

Nada llega solo. Carga de nuevo después de un cambio, o con [`every`](timers).

### Configurar Firebase

1. Crea un proyecto en console.firebase.google.com y añade una app web.
2. Copia su `projectId` y su `apiKey`.
3. En Authentication, activa Email/Password.
4. Crea una base Firestore, y pon esto en sus Rules:

@code

En Firebase, el `filter: {owner: me().id}` es obligatorio.

### ¿La clave está segura en el código?

Sí, esa clave es pública. **Las reglas del servicio protegen los datos,** así que escríbelas antes de que alguien use la app. rio rechaza las claves secretas.

### Roles

`me().role` viene de una custom claim en Firebase. Úsalo también en las reglas, no solo en `when`.

Ejemplo completo: [`firebase.rio`](examples/firebase.rio).

## services | Servicios en línea | Usar APIs en rio: peticiones, claves y Claude

Busca y envía información en internet. Pon las direcciones en `connects`, y la persona las permite la primera vez.

@code

### Peticiones

| Escribe | Qué hace |
|---|---|
| `get(address)` | Lee |
| `post`, `put`, `patch`, `remove` | Envían, cambian y eliminan |

| Opción | Qué es |
|---|---|
| `query: {…}` | Lo que va después del `?` en la dirección |
| `headers: {…}` | Cabeceras |
| `body: {…}` | Lo que se envía, como JSON |
| `form: {…}` | Lo que se envía, como formulario |
| `timeout: 120` | Cuántos segundos esperar. Sin él, 60 |
| `full: yes` | Da `{status, headers, body}`, y no se detiene en un problema |

El JSON ya viene leído: `answer.items[0].name`. Si el servicio se niega, la acción se detiene y muestra por qué.

### Claves

Nunca escribas una clave en el código. Dale un nombre en `secrets`: rio se la pide a la persona y la guarda cifrada.

@code

### Direcciones

- Solo funciona `https`, excepto para `localhost`.
- `*.example.com` permite toda dirección que termina así.
- El puerto hay que escribirlo: `localhost:3000`.

## api | Tu propia API | Hacer una API con rio: rutas, claves y webhooks

Otros programas pueden leer y cambiar los datos de la app mientras está abierta.

@code

### Rutas

| Escribe | Qué es |
|---|---|
| `route GET /products` | También `POST`, `PUT`, `PATCH` y `DELETE` |
| `/products/:id` | `id` es lo que vino en este lugar, como texto |
| `request.body`, `request.query`, `request.headers` | Lo que se envió. También `method`, `path`, `text` e `ip` |
| `result value` | Responde con JSON |
| `reply(404, value)` | Responde con otro estado |
| `stop "Envía un nombre."` | Responde 400 con el mensaje |

### Quién puede usarla

- Cada petición necesita la clave de la app: `Authorization: Bearer KEY`. Está en **Archivo**, **Clave de la API**.
- `route GET /status public` funciona sin la clave. En webhooks, comprueba la firma, como en [`whatsapp.rio`](examples/whatsapp.rio).
- Solo llega esta computadora. `api: 8080 open to network` la abre a la red local.
- Los límites son 20 MB por petición, y 600 peticiones por minuto.

# Compartir

## export | Exportar una app | Exportar una app rio a Windows, Linux o la web

En rio, ve a **Archivo**, **Exportar la app**, y elige un icono. Quien la recibe no necesita rio.

| Para | Qué recibes |
|---|---|
| Windows | Un `.exe` |
| Linux | Un `.AppImage`. Si no se abre, permite ejecutarlo en sus propiedades |
| Web | Un `index.html`, o un `.zip` con una página para cada pantalla |

Tus datos, contraseñas y claves nunca van dentro.

### Ponerla en la web

Envía los archivos a Vercel, Netlify, GitHub Pages u otro hosting. No hay servidor que mantener.

Cada pantalla tiene su dirección, como `/plans/`, y los buscadores las encuentran todas.

### Lo que no funciona en la web

| No funciona | Por qué, y qué usar |
|---|---|
| `list` | Vive en una computadora. Añade [`database: firebase`](database) |
| `secrets` | Cualquiera podría leerlas en la página |
| `api`, `route` | No hay un programa en marcha para responder |

Ejemplos: [`cafe.rio`](examples/cafe.rio), y [`launch.rio`](examples/launch.rio) con una lista de espera.
