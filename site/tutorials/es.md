# create-an-app-with-ai | Cómo crear una app con IA sin saber programar
Pide una app a Claude, ChatGPT u otra IA y recibe un solo archivo, que se abre con doble clic. Del pedido a la app funcionando, paso a paso.

Pides algo simple a una IA y recibes carpetas, comandos y un servidor por configurar. Con rio, la respuesta es **un archivo**. En este tutorial vas a crear una app para cuidar las plantas de tu casa. Este es el resultado:

@demo

## 1. Instala rio

[Descarga rio](download) para Windows o Linux y haz clic en **Instalar**. Es gratis y no pide registro. Si solo quieres probar, usa el [playground](playground), que funciona en el navegador.

## 2. Haz el pedido a la IA

Copia esto y pégalo en Claude, ChatGPT, Gemini u otra IA. El enlace le enseña el lenguaje completo.

```
https://riolang.org/llms-full.txt

Haz una app en rio para cuidar mis plantas. Quiero anotar el nombre,
el lugar de la casa, cada cuántos días la riego y el último riego.
Muestra cuáles tienen sed hoy, con un botón para marcar que la regué.
```

Si la IA dice que no puede abrir enlaces, abre la dirección, copia el texto de la página y pégalo junto con el pedido.

Un buen pedido dice tres cosas:

- **Qué guardar:** nombre, lugar, último riego.
- **Qué calcular:** cuáles tienen sed.
- **Qué mostrar:** la lista de hoy, con un botón.

## 3. Abre la app

La respuesta debe parecerse a esta:

```text
app "Mis Plantas"

memory
  list planta
    nombre
    lugar
    cada_días: number
    último_riego: date
    con_sed = not último_riego or today - último_riego >= cada_días

  total con_sed = count(planta where con_sed)

display
  screen "Hoy"
    number: con_sed
    for each p in planta where con_sed sort nombre
      row
        text: p.nombre + ", " + p.lugar
        space
        button: "Regada" do regar(p)
    if con_sed is 0
      text: "Nadie tiene sed hoy."

  screen "Plantas"
    table: planta
      show: nombre lugar cada_días último_riego
      sort: nombre

logic
  action regar(p)
    p.último_riego = today
    show "¡" + p.nombre + " está feliz!"
```

En rio, haz clic en **Nuevo proyecto**, abre la pestaña **Código**, pega el código y haz clic en **Guardar**. La app aparece al instante. También puedes guardar el texto como `plantas.rio` y hacer doble clic en el archivo.

## 4. Pide cambios

Envía el código de vuelta a la IA y di qué cambiar, una cosa a la vez: "agrega una foto a cada planta" o "muestra un calendario de los riegos". Reemplaza el código en rio y guarda. Lo que ya registraste sigue ahí.

## 5. Si aparece un error

rio muestra la línea, el motivo y un ejemplo correcto. Haz clic en **Copiar el mensaje**, pégalo en la conversación y pide a la IA que lo corrija. Suele bastar con una vez.

```sample
planta = nombre | lugar | cada_días | último_riego
planta: Helecho | Balcón | 2 | @-3
planta: Potus | Sala | 5 | @-5
planta: Suculenta | Oficina | 15 | @-4
planta: Albahaca | Cocina | 1 | @-1
planta: Orquídea | Dormitorio | 7 | @-2
```

# simple-crm | Cómo hacer un control de clientes simple y gratis
Un CRM solo tuyo, con embudo de ventas para arrastrar, previsión de lo que puede entrar y aviso de quién quedó olvidado. Funciona sin internet y sin pagos.

Una hoja de cálculo de clientes empieza bien y termina en desorden. Un CRM de empresa tiene demasiado. En este tutorial armas un **control de clientes a tu medida**, en un archivo, con los datos en tu computadora. Pruébalo aquí mismo:

@demo

## 1. Empieza por los clientes

`memory` es lo que guarda la app, y cada `list` dentro es un tipo de cosa. Escribe un campo en cada línea. En `display` están las pantallas. El formulario para agregar, editar y eliminar ya viene hecho.

```text
app "Mis Clientes"
  currency: USD

memory
  list cliente
    nombre
    teléfono: phone
    correo: email
    valor
    etapa: "Contacto" "Propuesta" "Ganado" "Perdido"

display
  screen "Clientes"
    table: cliente
      show: nombre teléfono valor etapa
      search: nombre teléfono
```

`teléfono: phone` dice qué tipo de campo es. En `valor` no hizo falta: rio entiende por el nombre que es dinero. Y `etapa`, con opciones después de los dos puntos, se vuelve una lista para elegir.

## 2. Muestra el embudo

Una línea convierte las etapas en columnas. Arrastrar una tarjeta cambia la etapa del cliente:

```text
display
  screen "Embudo"
    board: cliente by etapa
      show: nombre valor
```

## 3. Calcula cuánto puede entrar

Un cliente está abierto mientras no se gana ni se pierde. Así puedes sumar solo lo que sigue en juego:

```text
memory
  list cliente
    nombre
    teléfono: phone
    correo: email
    valor
    etapa: "Contacto" "Propuesta" "Ganado" "Perdido"
    abierto = etapa in ("Contacto", "Propuesta")

  total previsto = sum(cliente.valor where abierto)
```

## 4. Descubre a quién olvidaste

Guarda cada conversación con su fecha. Si el cliente está abierto y la última fue hace más de 14 días, queda marcado en la lista. La app completa:

```text
app "Mis Clientes"
  currency: USD

memory
  list cliente
    nombre
    teléfono: phone
    correo: email
    valor
    etapa: "Contacto" "Propuesta" "Ganado" "Perdido"
    charlas: many charla
    abierto = etapa in ("Contacto", "Propuesta")
    olvidado = abierto and last(charlas.fecha) < today - 14 days

  list charla
    resumen
    fecha: date

  total previsto = sum(cliente.valor where abierto)
  total ganado = sum(cliente.valor where etapa is "Ganado")
  total olvidados = count(cliente where olvidado)

display
  screen "Embudo"
    number: previsto
    number: ganado
    number: olvidados
    board: cliente by etapa
      show: nombre valor

  screen "Clientes"
    table: cliente
      show: nombre teléfono valor etapa
      search: nombre teléfono
      sort: nombre
      highlight: olvidado
```

Para anotar una conversación, haz clic en el cliente y agrégala en **Charlas**.

## Adáptalo a tu negocio

Cambia las etapas por las tuyas, como `"Presupuesto" "Aprobado" "En producción" "Entregado"`. Agrega los campos que falten, como `ciudad` o `cumpleaños: date`. Para abrir la misma lista en el trabajo y en casa, mira cómo [poner los datos en línea](tutorials/put-data-online).

```sample
cliente = nombre | teléfono | correo | valor | etapa
charla = resumen | fecha
cliente: Panadería Sol | 555-0110 | hola@panaderia.example | 1200 | Propuesta
  charla: Envié la propuesta | @-3
cliente: Clínica Norte | 555-0144 | ana@clinica.example | 4800 | Contacto
  charla: Primera reunión | @-20
cliente: Gimnasio Pino | 555-0127 | bruno@gimnasio.example | 2100 | Contacto
  charla: Pidió referencias | @-1
cliente: Hotel del Puerto | 555-0190 | clara@hotel.example | 9500 | Ganado
  charla: Firmó el contrato | @-6
cliente: Estudio Lumen | 555-0162 | diego@lumen.example | 1600 | Perdido
```

# expense-tracker | Cómo hacer una app de control de gastos
Anota lo que entra y lo que sale, mira a dónde va el dinero en un gráfico y síguelo mes a mes, sin dar acceso a tu banco a nadie.

Las apps de finanzas suelen mostrar anuncios, cobrar cada mes o pedir que conectes tu cuenta del banco. La tuya no necesita nada de eso. Aquí haces un **control de gastos que se queda en tu computadora**, cifrado:

@demo

## 1. Qué guardar

Cada línea de tu cuenta se vuelve un `movimiento`:

```text
memory
  list movimiento
    descripción
    monto: money
    fecha: date
    tipo: "Gasto" "Ingreso"
    categoría: "Comida" "Casa" "Transporte" "Salud" "Ocio" "Trabajo" "Otros"
```

La primera opción es la que ya viene elegida. Como casi todo es gasto, `Gasto` va primero.

## 2. Lo que vale para este mes

`month(fecha)` da el mes de una fecha. Al compararlo con el mes de hoy, la app sabe qué mostrar, y cambia de mes sola:

```text
    de_este_mes = month(fecha) is month(today)
```

## 3. Sumas y gráficos

`sum` suma, `where` filtra y `chart` dibuja. Esta es la app completa:

```text
app "Mis Gastos"
  currency: USD

memory
  list movimiento
    descripción
    monto: money
    fecha: date
    tipo: "Gasto" "Ingreso"
    categoría: "Comida" "Casa" "Transporte" "Salud" "Ocio" "Trabajo" "Otros"
    de_este_mes = month(fecha) is month(today)

  total entró = sum(movimiento.monto where tipo is "Ingreso" and de_este_mes)
  total salió = sum(movimiento.monto where tipo is "Gasto" and de_este_mes)
  total queda = entró - salió

display
  screen "Este mes"
    number: "Entró" entró
    number: "Salió" salió
    number: "Queda" queda
    chart: sum(movimiento.monto where tipo is "Gasto" and de_este_mes) by categoría
    table: movimiento where de_este_mes
      show: descripción monto categoría fecha
      sort: fecha down

  screen "Todos los meses"
    chart: sum(movimiento.monto where tipo is "Gasto") by month(fecha)
    table: movimiento
      show: descripción monto tipo categoría fecha
      search: descripción
      sort: fecha down
```

## 4. Pon un límite

¿Quieres un aviso cuando te pases? Cambia la pantalla por esta:

```text
display
  screen "Este mes"
    number: "Salió" salió
    if salió > 3000
      text: "Pasaste de $3.000 este mes." as warning

design
  warning
    color: danger
    weight: 600
```

## Para usarla de verdad

- **Anota en el momento.** Un gasto toma pocos segundos: descripción, monto y categoría.
- **Ten pocas categorías.** Con siete, el gráfico cuenta una historia. Con treinta, no.
- **Guarda una copia.** En **Archivo**, **Guardar una copia de los datos**, rio crea un archivo protegido con contraseña.

```sample
movimiento = descripción | monto | fecha | tipo | categoría
movimiento: Sueldo | 2400 | @0 | Ingreso | Trabajo
movimiento: Alquiler | 850 | @0 | Gasto | Casa
movimiento: Supermercado | 236.4 | @0 | Gasto | Comida
movimiento: Autobús | 45 | @0 | Gasto | Transporte
movimiento: Cine | 18 | @0 | Gasto | Ocio
movimiento: Farmacia | 27.5 | @0 | Gasto | Salud
movimiento: Panadería | 9.8 | @0 | Gasto | Comida
movimiento: Sueldo | 2400 | @-31 | Ingreso | Trabajo
movimiento: Alquiler | 850 | @-31 | Gasto | Casa
movimiento: Supermercado | 312 | @-33 | Gasto | Comida
movimiento: Concierto | 70 | @-35 | Gasto | Ocio
movimiento: Alquiler | 850 | @-62 | Gasto | Casa
movimiento: Supermercado | 290 | @-64 | Gasto | Comida
movimiento: Dentista | 120 | @-66 | Gasto | Salud
```

# inventory-control | Cómo hacer un control de inventario simple
Productos, cantidad mínima, aviso de lo que hay que comprar y botones para entradas y salidas. Un control de inventario para una tienda pequeña, en un archivo.

Descubrir que algo se acabó cuando el cliente lo pide sale caro. En este tutorial haces un **control de inventario con aviso de reposición** y botones para lo que entra y lo que sale:

@demo

## 1. Registra los productos

Cada producto tiene la cantidad que hay y la mínima que quieres tener. Comparar las dos dice qué se está acabando:

```text
memory
  list producto
    nombre
    proveedor
    cantidad: number
    mínimo: number
    costo: money
    precio: money
    por_acabarse = cantidad <= mínimo
```

Nadie llena `por_acabarse`. Se actualiza solo cuando cambia la cantidad.

## 2. Registra entradas y salidas

Una `action` son pasos que cambian algo. Esta saca del inventario, pero antes revisa que alcance:

```text
logic
  action salida(p)
    if p.cantidad < 1
      stop "No queda " + p.nombre + "."
    p.cantidad -= 1
```

`stop` interrumpe y muestra el aviso. Así el inventario nunca queda en negativo.

## 3. Júntalo todo

```text
app "Inventario"
  currency: USD

memory
  list producto
    nombre
    proveedor
    cantidad: number
    mínimo: number
    costo: money
    precio: money
    por_acabarse = cantidad <= mínimo
    invertido = cantidad * costo

  total productos = count(producto)
  total por_comprar = count(producto where por_acabarse)
  total dinero_en_inventario = sum(producto.invertido)

display
  screen "Mostrador"
    number: productos
    number: por_comprar
    number: dinero_en_inventario
    for each p in producto sort nombre
      row
        text: p.nombre as strong
        if p.por_acabarse
          text: "por acabarse" as warning
        space
        text: p.cantidad
        button: "Salió 1" do salida(p)
        button: "Entró 1" do entrada(p)

  screen "Comprar"
    table: producto where por_acabarse
      show: nombre proveedor cantidad mínimo
      sort: proveedor

  screen "Productos"
    table: producto
      show: nombre cantidad mínimo costo precio proveedor
      search: nombre proveedor
      sort: nombre
      highlight: por_acabarse

logic
  action entrada(p)
    p.cantidad += 1

  action salida(p)
    if p.cantidad < 1
      stop "No queda " + p.nombre + "."
    p.cantidad -= 1

design
  strong
    weight: 600

  warning
    color: danger
```

## 4. Envía la lista al proveedor

Un botón puede copiar la lista de compras para pegarla en WhatsApp:

```text
display
  screen "Comprar"
    button: "Copiar la lista" do copiar_lista()
    table: producto where por_acabarse
      show: nombre proveedor cantidad mínimo

logic
  action copiar_lista()
    lista = "Necesito:"
    for each p in producto where por_acabarse
      lista += "\n- " + p.nombre
    copy(lista)
    show "Lista copiada"
```

## Ideas para seguir

Agrega una foto a cada producto con el campo `foto`, o `caducidad: date` para ver qué vence primero. Para usarlo en más de una computadora, mira cómo [poner los datos en línea](tutorials/put-data-online).

```sample
producto = nombre | proveedor | cantidad | mínimo | costo | precio
producto: Café en grano 1 kg | Finca Alta | 14 | 6 | 12 | 21
producto: Taza blanca | Cerámica Luna | 3 | 8 | 4 | 11
producto: Filtros de papel | Casa del Café | 40 | 15 | 1.5 | 3.9
producto: Molino manual | Casa del Café | 2 | 2 | 28 | 49
producto: Prensa francesa | Casa del Café | 7 | 3 | 18 | 35
```

# appointment-book | Cómo hacer una agenda de citas
Las horas del día, el calendario del mes y cuánto entró, para un salón, una clínica o quien trabaja por su cuenta. Con botón para confirmar y terminar.

Un cuaderno no avisa quién falta por confirmar ni suma el mes. Aquí haces una **agenda de citas** con el día en una pantalla y el mes en otra:

@demo

## 1. Qué es una cita

```text
memory
  list cita
    cliente
    teléfono: phone
    fecha: date
    hora
    servicio: "Corte" "Color" "Uñas" "Masaje"
    estado: "Reservada" "Confirmada" "Hecha" "Faltó"
    precio: money
```

`servicio` y `estado` son listas para elegir. Cámbialas por las tuyas: `"Consulta" "Control"`, `"Baño" "Corte"` o lo que ofrezcas.

## 2. El día en una pantalla

La pantalla de hoy muestra solo lo de hoy, en orden de hora, con un botón que cambia según el estado:

```text
    for each c in cita where fecha is today sort hora
      row
        text: c.hora + " " + c.cliente
        space
        if c.estado is "Reservada"
          button: "Confirmar" do c.estado = "Confirmada"
        else if c.estado is "Confirmada"
          button: "Terminar" do c.estado = "Hecha"
```

## 3. La agenda completa

```text
app "Agenda"
  currency: USD

memory
  list cita
    cliente
    teléfono: phone
    fecha: date
    hora
    servicio: "Corte" "Color" "Uñas" "Masaje"
    estado: "Reservada" "Confirmada" "Hecha" "Faltó"
    precio: money
    de_hoy = fecha is today

  total hoy = count(cita where de_hoy)
  total por_confirmar = count(cita where de_hoy and estado is "Reservada")
  total ingresos_del_mes = sum(cita.precio where estado is "Hecha" and month(fecha) is month(today))

display
  screen "Hoy"
    number: hoy
    number: por_confirmar
    number: ingresos_del_mes
    for each c in cita where de_hoy sort hora
      row
        text: c.hora as strong
        text: c.cliente + ", " + c.servicio
        space
        text: c.estado as muted
        if c.estado is "Reservada"
          button: "Confirmar" do c.estado = "Confirmada"
        else if c.estado is "Confirmada"
          button: "Terminar" do c.estado = "Hecha"
    button: "Nueva cita" do open new cita(fecha: today)

  screen "Calendario"
    calendar: cita by fecha
      show: hora cliente
      sort: hora

  screen "Todas"
    table: cita
      show: cliente fecha hora servicio precio estado
      search: cliente teléfono
      sort: fecha down

design
  strong
    weight: 700

  muted
    color: muted
```

Escribe la hora siempre con cuatro números, como `09:30`, para que el orden sea correcto.

## 4. Copia el recordatorio

Este botón deja el mensaje listo para pegarlo en la conversación con el cliente:

```text
logic
  action recordar(c)
    copy("Hola, " + c.cliente + ". Tu cita es hoy a las " + c.hora + ". ¿La confirmo?")
    show "Mensaje copiado"
```

Pon `button: "Recordar" do recordar(c)` al lado del botón de confirmar.

```sample
cita = cliente | teléfono | fecha | hora | servicio | estado | precio
cita: Ana Costa | 555-0110 | @0 | 09:00 | Corte | Hecha | 30
cita: Bruno Díaz | 555-0121 | @0 | 10:30 | Corte | Confirmada | 25
cita: Clara Núñez | 555-0133 | @0 | 14:00 | Color | Reservada | 80
cita: Diego Álvarez | 555-0148 | @0 | 16:15 | Masaje | Reservada | 50
cita: Elisa Prado | 555-0151 | @1 | 11:00 | Uñas | Reservada | 20
cita: Hugo Martín | 555-0172 | @3 | 09:30 | Corte | Confirmada | 25
cita: Julia Reyes | 555-0186 | @-2 | 15:00 | Color | Faltó | 80
```

# put-data-online | Cómo poner los datos de tu app en línea con Firebase
Mira los mismos datos en el trabajo, en casa y en el navegador. Es una línea de código y una configuración que haces una vez, con cada clic explicado.

Los datos de una app rio se quedan en tu computadora. Si quieres abrirlos en **más de un lugar**, una línea manda todo a Firebase, la base de datos de Google. El resto del código no cambia. Esta es la app del tutorial, y puede ser la tuya:

@demo

## 1. Crea el proyecto

1. Entra en [console.firebase.google.com](https://console.firebase.google.com) con tu cuenta de Google y crea un proyecto. Google Analytics no hace falta.
2. En la página del proyecto, agrega una app **Web**, con el icono `</>`, y ponle cualquier nombre.
3. Aparecerá un código con varios valores. Guarda solo dos: el `projectId` y la `apiKey`.

## 2. Activa las cuentas

1. En el menú, abre **Authentication** y comienza.
2. Elige **Correo electrónico/contraseña**, activa la primera opción y guarda.

## 3. Crea la base de datos

1. En el menú, abre **Firestore Database** y crea una base de datos. No es Realtime Database, que tiene un nombre parecido.
2. Elige un lugar cercano. No se puede cambiar después.
3. Empieza en **modo de producción**.

## 4. Pega las reglas

Las reglas deciden quién ve qué. En la pestaña **Reglas** de Firestore, borra lo que haya, pega esto y publica:

@rules

Dicen que cada persona alcanza solo lo suyo. No te saltes este paso: la clave de la app es pública, y las reglas son las que protegen los datos.

## 5. Escribe la línea

Pon `database` justo debajo del nombre de la app, con tus dos valores:

```text
app "Mis Tareas"
  database: firebase "id-del-proyecto", "clave"

memory
  list tarea
    título
    plazo: date
    hecha: yes or no
    atrasada = not hecha and plazo < today

  total abiertas = count(tarea where not hecha)

display
  screen "Tareas"
    number: abiertas
    table: tarea
      show: título plazo hecha
      sort: plazo
      highlight: atrasada
```

Guarda. La app pide permiso para usar internet y muestra una pantalla para iniciar sesión, que ya viene con rio. Crea tu cuenta y úsala. En otra computadora, abre el mismo archivo y entra con el mismo correo.

Si la app ya tenía datos, rio pregunta si quieres enviarlos. También se quedan en la computadora.

## Si algo no funciona

| Lo que aparece | Qué hacer |
|---|---|
| "Las reglas del servicio no permiten" | Revisa el paso 4. Las reglas nuevas pueden tardar unos minutos: espera y haz clic en **Intentar de nuevo** |
| "Activa las cuentas con correo y contraseña" | Vuelve al paso 2 |
| "El servicio no conoce la clave" | Copia la `apiKey` otra vez, sin espacios |

## Bueno saber

- La app ahora necesita internet.
- Lo que cambia en una computadora aparece en la otra en cerca de medio minuto.
- Cada cuenta ve solo sus propios datos. Para que un equipo vea la misma lista, usen la misma cuenta, o mira los [datos compartidos](docs/firebase).
- Firebase tiene un plan gratis con límites por día. Revisa los números en su sitio.

```sample
tarea = título | plazo | hecha
tarea: Enviar el presupuesto | @1 | no
tarea: Llamar a la imprenta | @-2 | no
tarea: Renovar el dominio | @6 | no
tarea: Pagar al proveedor | @0 | yes
tarea: Pedir cita al dentista | @9 | no
```

# publish-a-website | Cómo crear un sitio de una página y publicarlo gratis
Una página para tu negocio, con servicios, precios y botón de WhatsApp, hecha en un archivo. Después, ponla en línea sin pagar alojamiento.

Para mostrar lo que haces, basta una buena página. En este tutorial creas **un sitio con servicios y contacto** y lo publicas gratis. Esta es la página, funcionando:

@demo

## 1. Escribe la página

En un sitio no hay `memory`, solo las pantallas y su aspecto. En `display` está lo que dice la página, y en `design` cómo se ve. Las palabras después de `as` unen uno con otro. Este es el archivo entero. Cambia los textos y el teléfono por los tuyos:

```text
app "El Jardín de Lía"
  language: es
  about: "Jardinería para casas y balcones, con la primera visita gratis."

display
  screen "Inicio" as page
    box as portada
      text: "Un jardín que cabe en tu casa." as headline
      text: "Diseño, plantación y cuidado, del balcón al patio." as lead
      row as lower
        link: "Escribir por WhatsApp" to "https://wa.me/15555550110" as botón
    grid as services
      for each s in [{nombre: "Diseño", texto: "Un jardín pensado para la luz que tienes.", precio: "desde $90"}, {nombre: "Plantación", texto: "Tierra, macetas y plantas, todo en su lugar.", precio: "desde $150"}, {nombre: "Cuidado mensual", texto: "Poda, abono y una visita al mes.", precio: "$45 al mes"}]
        box as roomy
          subtitle: s.nombre
          text: s.texto
          text: s.precio as cost
    subtitle: "Preguntas"
    text: "¿Atienden apartamentos? Sí, los balcones pequeños son nuestra parte favorita."
    text: "¿La visita se paga? No, la primera es gratis."

design
  app
    accent: #2f7d4f
    font: "Georgia, serif"
    round: 14
    tabs: hidden

  portada
    background: "linear-gradient(135deg, #1f5a38, #58a86f)"
    color: white
    space_inside: 64 40
    round: 22
    phone
      space_inside: 36 22

  botón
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

`about` es el texto que los buscadores muestran debajo del nombre. En el enlace de WhatsApp, usa el código del país y el número, solo con cifras.

## 2. Míralo en el teléfono

Haz más angosta la ventana de rio. Lo que está dentro de `phone`, como el `size: 30` de `headline`, vale solo en pantallas pequeñas. La cuadrícula de servicios se acomoda sola.

## 3. Exporta para la web

En rio, abre **Archivo**, **Exportar la app** y elige **Web**. En el [playground](playground), el botón es **Exportar para la web**. Recibes un `index.html`. Si el sitio tiene más de una pantalla, es un `.zip`: extráelo antes de publicar.

## 4. Ponlo en línea

El camino más corto es Netlify Drop:

1. Pon el `index.html` en una carpeta vacía.
2. Abre [app.netlify.com/drop](https://app.netlify.com/drop) y arrastra la carpeta a la página.
3. El sitio recibe una dirección. Crea la cuenta gratis para que siga en línea y para cambiar el nombre.

Vercel, GitHub Pages y otros servicios también sirven, porque es un sitio común, sin servidor.

## 5. Aparece en Google

- En `about`, escribe qué haces y para quién, con las palabras que usa la gente.
- Cuando tengas un dominio, pon `site: "https://tudominio.com"` debajo de `app` y exporta de nuevo.
- Agrega el sitio a [Google Search Console](https://search.google.com/search-console) y pide que lo indexe.

¿Quieres más ideas para el diseño? Mira los [ejemplos](examples) de páginas listas.

# turn-an-app-into-a-program | Cómo convertir tu app en un programa para enviar a alguien
Crea un .exe para Windows o un .AppImage para Linux que se abre con doble clic, sin instalar nada. Con su propio icono y sin tus datos.

Tu app quedó bien y alguien te pidió una copia. Esa persona no necesita instalar rio ni ver código. En este tutorial haces una **calculadora de precios** y la conviertes en un programa:

@demo

## 1. La app

Esta calculadora no guarda nada. Un `temporary` es lo que está en la pantalla por ahora, una `formula` calcula, y el resultado cambia mientras escribes:

```text
app "Precio Justo"
  currency: USD

memory
  temporary material = "20"
  temporary horas = "3"
  temporary valor_hora = "18"
  temporary ganancia = "20"

display
  screen "Calculadora"
    title: "¿Cuánto cobrar?"
    grid: 2
      column
        text: "Material"
        field: material "20"
      column
        text: "Horas de trabajo"
        field: horas "3"
      column
        text: "Valor de tu hora"
        field: valor_hora "18"
      column
        text: "Ganancia en %"
        field: ganancia "20"
    number: "Costo" money(costo())
    number: "Cobra" money(precio())
    button: "Copiar el precio" do copy(money(precio()))

logic
  formula costo()
    result number(material) + number(horas) * number(valor_hora)

  formula precio()
    result costo() * (1 + number(ganancia) / 100)
```

## 2. Elige el icono

Una imagen cuadrada, en PNG, queda mejor. Si no eliges ninguna, el programa usa el icono de rio.

## 3. Exporta

1. Abre la app en rio y ve a **Archivo**, **Exportar la app**.
2. Elige **Windows** o **Linux**. También puedes hacer uno para el otro sistema.
3. Elige la imagen y haz clic en **Exportar**.

El resultado es un solo archivo, con el nombre de la app.

## 4. Envíalo

- **Comparte un enlace**, como Google Drive o Dropbox. Muchos correos y chats bloquean programas.
- **En Windows**, puede aparecer un aviso, porque el programa no tiene firma digital. La persona hace clic en **Más información** y en **Ejecutar de todas formas**. Avísale antes, para que sepa que es tuyo.
- **En Linux**, si no se abre, hay que permitir la ejecución en las propiedades del archivo.

## Qué va incluido, y qué no

El código y las imágenes de la app van. **Tus datos, tus contraseñas y tus claves nunca van.** Quien la recibe empieza con la app vacía, y lo que agregue se queda en su computadora.

Cuando mejores la app, expórtala y envíala de nuevo. Los datos de la persona siguen ahí, porque rio reconoce que es la misma app.

Si usa el teléfono, exporta para la web: mira cómo [publicar un sitio](tutorials/publish-a-website).
