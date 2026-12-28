"""Every word of rio with a short explanation, in the languages of the site.

One line for each: word | example | English | Portuguese | Spanish. A line with "# " starts a group.
build.py stops when a word of src/lang.rs is missing here.
"""

GLOSSARY = r'''
# Blocks | Blocos | Bloques
app | app "My Clients" | Starts the file and gives the app its name. Its settings go under it. | Começa o arquivo e dá nome ao app. As configurações vão embaixo. | Empieza el archivo y da nombre a la app. Sus ajustes van debajo.
memory | memory | What the app keeps: lists, totals and temporary values. | O que o app guarda: listas, totais e valores temporários. | Lo que la app guarda: listas, totales y valores temporales.
display | display | The screens of the app. | As telas do app. | Las pantallas de la app.
logic | logic | What the app does: actions, formulas and what runs by itself. | O que o app faz: ações, fórmulas e o que roda sozinho. | Lo que la app hace: acciones, fórmulas y lo que se ejecuta solo.
design | design | How things look. Each name inside it is a look. | A aparência das coisas. Cada nome dentro dele é um visual. | Cómo se ven las cosas. Cada nombre dentro es un aspecto.
list | list client | In memory: a kind of thing to store, with its fields. Each one saved is a record. | Em memory: um tipo de coisa para guardar, com seus campos. Cada uma salva é um registro. | En memory: un tipo de cosa para guardar, con sus campos. Cada una guardada es un registro.
total | total sold = sum(sale.value) | In memory: a calculation about everything that is stored. | Em memory: um cálculo sobre tudo o que está guardado. | En memory: un cálculo sobre todo lo que está guardado.
temporary | temporary search = "" | In memory: a value remembered while the app is open. It isn't saved. | Em memory: um valor lembrado enquanto o app está aberto. Não é salvo. | En memory: un valor recordado mientras la app está abierta. No se guarda.
formula | formula double(x) | In logic: steps that calculate and give a value back. | Em logic: passos que calculam e devolvem um valor. | En logic: pasos que calculan y devuelven un valor.
action | action save() | In logic: steps that change something, like a record or a temporary value. | Em logic: passos que mudam algo, como um registro ou um valor temporário. | En logic: pasos que cambian algo, como un registro o un valor temporal.
screen | screen "Home" | In display: what is shown. Each screen is a tab, and a page on the web. | Em display: o que é mostrado. Cada tela é uma aba, e uma página na web. | En display: lo que se muestra. Cada pantalla es una pestaña, y una página en la web.
hidden | screen "Details" hidden | A screen without a tab, opened with go or a link. | Uma tela sem aba, aberta com go ou um link. | Una pantalla sin pestaña, que se abre con go o un enlace.
start | start | Steps done once, when the app opens. | Passos feitos uma vez, quando o app abre. | Pasos que se hacen una vez, al abrir la app.
every | every 10 minutes | Steps repeated from time to time. | Passos repetidos de tempos em tempos. | Pasos que se repiten cada cierto tiempo.
route | route GET /clients | An address of the app's own API, for other programs to use. | Um endereço da API do próprio app, para outros programas usarem. | Una dirección de la API de la propia app, para que la usen otros programas.
words | words pt | The texts of the app in another language. | Os textos do app em outra língua. | Los textos de la app en otro idioma.

# App settings | Configurações do app | Ajustes de la app
currency | currency: BRL | The currency of the money in the app. | A moeda dos valores em dinheiro do app. | La moneda de los valores en dinero de la app.
connects | connects: api.example.com | The internet addresses the app may talk to. | Os endereços da internet com que o app pode conversar. | Las direcciones de internet con las que la app puede hablar.
secrets | secrets: service_key | Keys that rio asks the person for and keeps encrypted, out of the code. | Chaves que o rio pede à pessoa e guarda criptografadas, fora do código. | Claves que rio pide a la persona y guarda cifradas, fuera del código.
api | api: 8080 | Turns on the app's own API, at that port. | Liga a API do próprio app, nessa porta. | Activa la API de la propia app, en ese puerto.
database | database: firebase "my-project", "AIza..." | Where the records of the lists live. With this line they go to Firebase, and without it they stay on the computer. | Onde os registros das listas moram. Com esta linha eles vão para o Firebase, e sem ela ficam no computador. | Dónde viven los registros de las listas. Con esta línea van a Firebase, y sin ella se quedan en la computadora.
firebase | firebase: "my-project", "AIza..." | Keeps accounts and records online, with Firebase. | Guarda contas e registros online, com o Firebase. | Guarda cuentas y registros en línea, con Firebase.
language | language: en | The language the app is written in, when it has words in others. | A língua em que o app foi escrito, quando ele tem words em outras. | El idioma en que se escribió la app, cuando tiene words en otros.
site | site: "https://example.com" | Where the app will be on the web, for search engines and shared links. | Onde o app vai ficar na web, para buscadores e links compartilhados. | Dónde estará la app en la web, para buscadores y enlaces compartidos.
about | about: "Plans and prices" | What search engines show about the app, or about one screen. | O que os buscadores mostram sobre o app, ou sobre uma tela. | Lo que los buscadores muestran sobre la app, o sobre una pantalla.
picture | picture: "social.png" | The picture that shows when a link to the page is shared. | A imagem que aparece quando um link da página é compartilhado. | La imagen que aparece cuando se comparte un enlace a la página.

# Kinds of fields | Tipos de campo | Tipos de campo
text | nickname: text | A short text. | Um texto curto. | Un texto corto.
long_text | story: long_text | A text with many lines. | Um texto de várias linhas. | Un texto de varias líneas.
number | weight: number | A number, to calculate with. | Um número, para fazer contas. | Un número, para hacer cuentas.
money | rent: money | A number shown in the currency of the app. | Um número mostrado na moeda do app. | Un número que se muestra en la moneda de la app.
date | party: date | A day, chosen in a calendar. | Um dia, escolhido em um calendário. | Un día, elegido en un calendario.
phone | contact: phone | A phone number. | Um número de telefone. | Un número de teléfono.
email | contact: email | An email address. | Um endereço de email. | Una dirección de email.
password | password: password | A password. It is scrambled when saved and never shown. | Uma senha. É embaralhada ao salvar e nunca aparece. | Una contraseña. Se cifra al guardarla y nunca se muestra.
image | cover: image | A picture, kept with the encrypted data. | Uma imagem, guardada junto dos dados criptografados. | Una imagen, guardada con los datos cifrados.
video | lesson: video | A video, kept with the data. | Um vídeo, guardado junto dos dados. | Un video, guardado con los datos.
audio | memo: audio | A sound, kept with the data. | Um som, guardado junto dos dados. | Un sonido, guardado con los datos.
file | contract: file | Any file, kept with the data. | Qualquer arquivo, guardado junto dos dados. | Cualquier archivo, guardado con los datos.
yes or no | paid: yes or no | A box to tick. It starts empty. | Uma caixa de marcar. Começa vazia. | Una casilla para marcar. Empieza vacía.
one | seller: one person | A record of another list. | Um registro de outra lista. | Un registro de otra lista.
many | staff: many person | Many records of another list. | Vários registros de outra lista. | Varios registros de otra lista.
allow | allow see: owner is me() | Who can see, add, change or delete the records. | Quem pode ver, criar, mudar ou apagar os registros. | Quién puede ver, crear, cambiar o borrar los registros.

# Parts of the screen | Partes da tela | Partes de la pantalla
title | title: "My notes" | The largest text of the screen. | O maior texto da tela. | El texto más grande de la pantalla.
subtitle | subtitle: "This week" | A smaller title, for a part of the screen. | Um título menor, para uma parte da tela. | Un título menor, para una parte de la pantalla.
text | text: "Hi " + name | A text, or the result of a calculation. | Um texto, ou o resultado de um cálculo. | Un texto, o el resultado de un cálculo.
markdown | markdown: about | A longer text with headings, lists, tables and links, written in Markdown. | Um texto maior com títulos, listas, tabelas e links, escrito em Markdown. | Un texto más largo con títulos, listas, tablas y enlaces, escrito en Markdown.
code | code: answer | A text exactly as it is, in letters of the same width. | Um texto exatamente como é, em letras da mesma largura. | Un texto tal como es, en letras del mismo ancho.
image | image: "logo.png" | Shows a picture. | Mostra uma imagem. | Muestra una imagen.
video | video: "tour.mp4" | Shows a video. | Mostra um vídeo. | Muestra un video.
audio | audio: "song.mp3" | Plays a sound. | Toca um som. | Reproduce un sonido.
frame | frame: "https://example.com" | Another page inside this one. In a window it is a link. | Outra página dentro desta. Em uma janela, é um link. | Otra página dentro de esta. En una ventana, es un enlace.
link | link: "Prices" to "Prices" | Opens another screen or an address of the internet. | Abre outra tela ou um endereço da internet. | Abre otra pantalla o una dirección de internet.
button | button: "Save" do save() | Does something when clicked. | Faz algo quando é clicado. | Hace algo al hacer clic.
field | field: search "Search" | A field to type in, that fills a temporary value. | Um campo para digitar, que preenche um valor temporário. | Un campo para escribir, que llena un valor temporal.
long field | long field: draft "Message" | A field to type many lines. | Um campo para digitar várias linhas. | Un campo para escribir muchas líneas.
checkbox | checkbox: only_open "Only open" | A box that turns a value on and off. | Uma caixa que liga e desliga um valor. | Una casilla que enciende y apaga un valor.
choice | choice: city from ["Rio", "Lisbon"] | A choice from a list. | Uma escolha de uma lista. | Una elección de una lista.
upload | upload: document | Lets the person choose a file. | Deixa a pessoa escolher um arquivo. | Permite a la persona elegir un archivo.
row | row | Puts parts side by side. | Coloca partes lado a lado. | Pone partes una al lado de otra.
column | column | Puts parts one below the other. | Coloca partes uma embaixo da outra. | Pone partes una debajo de otra.
box | box | A card around other parts. | Um cartão em volta de outras partes. | Una tarjeta alrededor de otras partes.
grid | grid: 3 | Parts in columns of the same size. | Partes em colunas do mesmo tamanho. | Partes en columnas del mismo tamaño.
divider | divider | A thin line between parts. | Uma linha fina entre partes. | Una línea fina entre partes.
space | space | An empty space that pushes what comes next to the end. | Um espaço vazio que empurra o que vem depois para o fim. | Un espacio vacío que empuja lo que sigue hasta el final.
popup | popup: adding "New client" | A window over the screen, open while a value is true. | Uma janela sobre a tela, aberta enquanto um valor é verdadeiro. | Una ventana sobre la pantalla, abierta mientras un valor es verdadero.
form | form: client | The fields to add a record, or to edit one. | Os campos para criar um registro, ou editar um. | Los campos para crear un registro, o editar uno.
number | number: "Open" count(task) | A value in large type. | Um valor em letras grandes. | Un valor en letras grandes.
chart | chart: sum(expense.value) by category | Bars that compare groups. | Barras que comparam grupos. | Barras que comparan grupos.
table | table: client | Records in rows, ready to add and edit. | Registros em linhas, prontos para criar e editar. | Registros en filas, listos para crear y editar.
cards | cards: note | Records as cards. | Registros em cartões. | Registros en tarjetas.
board | board: deal by stage | Columns with cards to drag from one to another. | Colunas com cartões para arrastar de uma para outra. | Columnas con tarjetas para arrastrar de una a otra.
calendar | calendar: bill by due_date | A month, with each record on its day. | Um mês, com cada registro no seu dia. | Un mes, con cada registro en su día.
languages | languages | Lets the person choose the language of the app. | Deixa a pessoa escolher a língua do app. | Permite a la persona elegir el idioma de la app.
dark_switch | dark_switch | A button that changes between light and dark. | Um botão que troca entre claro e escuro. | Un botón que cambia entre claro y oscuro.

# Lines of a list | Linhas de uma lista | Líneas de una lista
show | show: name phone | The fields that appear. It goes inside a table, cards, a board or a calendar. | Os campos que aparecem. Vai dentro de uma tabela, cartões, quadro ou calendário. | Los campos que aparecen. Va dentro de una tabla, tarjetas, tablero o calendario.
search | search: name phone | A search box, inside a table or cards. | Uma caixa de busca, dentro de uma tabela ou cartões. | Un cuadro de búsqueda, dentro de una tabla o tarjetas.
sort | sort: value down | The order of the records. With down, the greatest comes first. | A ordem dos registros. Com down, o maior vem primeiro. | El orden de los registros. Con down, el mayor va primero.
highlight | highlight: late | Marks the records where something is true. | Destaca os registros em que algo é verdadeiro. | Destaca los registros en los que algo es verdadero.
click | click: choose | What happens when a record is clicked. | O que acontece quando um registro é clicado. | Lo que pasa al hacer clic en un registro.

# Words that join | Palavras que ligam | Palabras que unen
do | button: "Save" do save() | What happens when a part is used. | O que acontece quando uma parte é usada. | Lo que pasa cuando se usa una parte.
to | link: "Site" to "https://example.com" | Where a link goes. | Para onde um link vai. | A dónde va un enlace.
from | choice: chosen from client | Where the choices come from. | De onde vêm as opções. | De dónde vienen las opciones.
as | box as card | Gives a part a look of design. | Dá a uma parte um visual de design. | Le da a una parte un aspecto de design.
when | screen "Team" when me() | The screen or the action only exists while this is true. | A tela ou a action só existe enquanto isso é verdadeiro. | La pantalla o la action solo existe mientras esto es verdadero.
where | client where stage is "Won" | Keeps only the records that match. | Fica só com os registros que combinam. | Se queda solo con los registros que coinciden.
by | chart: count(task) by stage | What splits into groups, columns or days. | O que separa em grupos, colunas ou dias. | Lo que separa en grupos, columnas o días.
sort | client where open sort name | Puts a list in order. | Coloca uma lista em ordem. | Ordena una lista.
down | client sort value down | From the greatest to the smallest. | Do maior para o menor. | De mayor a menor.
limit | client sort name limit 10 | Takes only the first ones. | Pega só os primeiros. | Toma solo los primeros.
is | stage is "Won" | Whether two values are the same. | Se dois valores são iguais. | Si dos valores son iguales.
is not | stage is not "Lost" | Whether two values are different. | Se dois valores são diferentes. | Si dos valores son diferentes.
in | stage in ("Lead", "Won") | Whether a value is one of several. | Se um valor é um entre vários. | Si un valor es uno entre varios.
and | paid and late | Both have to be true. | Os dois precisam ser verdadeiros. | Los dos tienen que ser verdaderos.
or | paid or late | One of them is enough. | Basta um deles. | Basta con uno de ellos.
not | not paid | The opposite. Also tells whether something is empty. | O contrário. Também diz se algo está vazio. | Lo contrario. También dice si algo está vacío.

# Fixed values | Valores fixos | Valores fijos
yes, no | temporary adding = no | True and false. | Verdadeiro e falso. | Verdadero y falso.
empty | temporary chosen = empty | Nothing. | Nada. | Nada.
today | due_date < today | The day it is. | O dia de hoje. | El día de hoy.
now | format(now, "HH:mm") | The day and the time it is. | O dia e a hora de agora. | El día y la hora de ahora.
days | today - 14 days | An amount of days, to add to a date or take from it. | Uma quantidade de dias, para somar a uma data ou tirar dela. | Una cantidad de días, para sumar a una fecha o restar de ella.
this | count(task where owner is this) | The record being looked at. | O registro que está sendo olhado. | El registro que se está mirando.
id | find(client, 12).id | The number every record has, which never repeats. | O número que todo registro tem, e que nunca se repete. | El número que tiene cada registro, y que nunca se repite.

# Steps | Passos | Pasos
if, else | if stock is 0 | Does or shows something only in some cases. | Faz ou mostra algo só em alguns casos. | Hace o muestra algo solo en algunos casos.
then | if late then "Late" else "On time" | Chooses between two values, in one line. | Escolhe entre dois valores, em uma linha. | Elige entre dos valores, en una línea.
for each | for each item in list | Repeats for each item. | Repete para cada item. | Repite para cada elemento.
while | while x > 0 | Repeats while something is true. | Repete enquanto algo é verdadeiro. | Repite mientras algo es verdadero.
break | break | Leaves the repetition. | Sai da repetição. | Sale de la repetición.
continue | continue | Goes to the next turn of the repetition. | Vai para a próxima volta da repetição. | Pasa a la siguiente vuelta de la repetición.
result | result price * 2 | Ends a formula and gives its value. | Termina uma formula e dá o valor dela. | Termina una formula y da su valor.
try, otherwise | try | If something goes wrong, does what is under otherwise. | Se algo der errado, faz o que está embaixo de otherwise. | Si algo sale mal, hace lo que está debajo de otherwise.
add | add note(text: "Hi") | Creates a record. | Cria um registro. | Crea un registro.
delete | delete record | Deletes a record, or each one of a list. | Apaga um registro, ou cada um de uma lista. | Borra un registro, o cada uno de una lista.
show | show "Saved" | A short message at the bottom of the window. | Uma mensagem curta embaixo na janela. | Un mensaje corto abajo en la ventana.
stop | stop "Fill in the name." | Stops and says what is wrong. | Para e diz o que está errado. | Se detiene y dice qué está mal.
go | go "Clients" | Opens another screen. | Abre outra tela. | Abre otra pantalla.
open | open new client | Opens the form of a record, or of a new one. | Abre o formulário de um registro, ou de um novo. | Abre el formulario de un registro, o de uno nuevo.
log | log value | Writes a note under the code, to find out what is going on. | Escreve uma nota embaixo do código, para entender o que está acontecendo. | Escribe una nota debajo del código, para entender qué está pasando.

# Over many records | Sobre vários registros | Sobre varios registros
sum | sum(sale.value) | Adds everything up. | Soma tudo. | Suma todo.
count | count(client) | How many there are. | Quantos existem. | Cuántos hay.
average | average(sale.value) | The average. | A média. | El promedio.
min | min(sale.value) | The smallest value. | O menor valor. | El valor más pequeño.
max | max(sale.value) | The greatest value. | O maior valor. | El valor más grande.
first | first(notes.date) | The first one. For dates, the oldest. | O primeiro. Em datas, a mais antiga. | El primero. En fechas, la más antigua.
last | last(notes.date) | The last one. For dates, the newest. | O último. Em datas, a mais recente. | El último. En fechas, la más reciente.
find | find(client, 12) | The record with that id. | O registro com esse id. | El registro con ese id.

# Numbers | Números | Números
round | round(x, 2) | Rounds, with as many decimals as you say. | Arredonda, com quantas casas você disser. | Redondea, con los decimales que digas.
floor | floor(2.9) | Rounds down: 2. | Arredonda para baixo: 2. | Redondea hacia abajo: 2.
ceil | ceil(2.1) | Rounds up: 3. | Arredonda para cima: 3. | Redondea hacia arriba: 3.
abs | abs(-5) | Without the minus sign: 5. | Sem o sinal de menos: 5. | Sin el signo menos: 5.
sqrt | sqrt(9) | The square root: 3. | A raiz quadrada: 3. | La raíz cuadrada: 3.
power | power(2, 3) | One number raised to another: 8. | Um número elevado a outro: 8. | Un número elevado a otro: 8.
random | random(6) | A number by chance, from 1 to 6. | Um número ao acaso, de 1 a 6. | Un número al azar, de 1 a 6.
number | number("12,50") | Turns a text into a number. | Transforma um texto em número. | Convierte un texto en número.
range | range(5) | The numbers from 1 to 5, as a list. | Os números de 1 a 5, em uma lista. | Los números del 1 al 5, en una lista.
money | money(1200) | Shows a number in the currency of the app. | Mostra um número na moeda do app. | Muestra un número en la moneda de la app.
format | format(x, 2) | Shows a number with decimals, or a date the way you want. | Mostra um número com casas decimais, ou uma data do jeito que você quiser. | Muestra un número con decimales, o una fecha como quieras.

# Texts | Textos | Textos
text | text(12) | Turns a value into text. | Transforma um valor em texto. | Convierte un valor en texto.
upper | upper("rio") | In capital letters. | Em letras maiúsculas. | En letras mayúsculas.
lower | lower("RIO") | In small letters. | Em letras minúsculas. | En letras minúsculas.
trim | trim(email) | Takes out the spaces around. | Tira os espaços em volta. | Quita los espacios de los lados.
length | length(name) | How many letters, or items in a list. | Quantas letras, ou itens em uma lista. | Cuántas letras, o elementos en una lista.
contains | contains(email, "@") | Whether a text or a list has something. | Se um texto ou uma lista tem algo. | Si un texto o una lista tiene algo.
starts_with | starts_with(code, "BR") | Whether a text starts like that. | Se um texto começa assim. | Si un texto empieza así.
ends_with | ends_with(name, ".pdf") | Whether a text ends like that. | Se um texto termina assim. | Si un texto termina así.
replace | replace(text, "a", "b") | Changes one part for another. | Troca uma parte por outra. | Cambia una parte por otra.
split | split("a,b", ",") | Cuts a text into a list. | Corta um texto em uma lista. | Corta un texto en una lista.
join | join(names, ", ") | Joins a list into one text. | Junta uma lista em um texto. | Une una lista en un texto.
slice | slice(text, 0, 10) | A piece of a text or of a list. | Um pedaço de um texto ou de uma lista. | Un trozo de un texto o de una lista.

# Lists and named values | Listas e valores com nome | Listas y valores con nombre
append | append(list, item) | The list with one more item at the end. | A lista com mais um item no fim. | La lista con un elemento más al final.
reverse | reverse(list) | The list from back to front. | A lista de trás para frente. | La lista de atrás hacia adelante.
unique | unique(list) | The list without repeated items. | A lista sem itens repetidos. | La lista sin elementos repetidos.
keys | keys(person) | The names in a named value. | Os nomes em um valor com nome. | Los nombres en un valor con nombre.
values | values(person) | The values in a named value. | Os valores em um valor com nome. | Los valores en un valor con nombre.

# Dates | Datas | Fechas
date | date("2027-01-31") | Turns a text into a date. | Transforma um texto em data. | Convierte un texto en fecha.
day | day(today) | The day of the month. | O dia do mês. | El día del mes.
weekday | weekday(today) | The day of the week, like monday. | O dia da semana, como monday. | El día de la semana, como monday.
month | month(today) | The month with its year, like 2027-01. | O mês com o ano, como 2027-01. | El mes con el año, como 2027-01.
year | year(today) | The year. | O ano. | El año.
minutes_between | minutes_between(start, now) | How many minutes from one time to another. | Quantos minutos de uma hora até outra. | Cuántos minutos de una hora a otra.

# People and accounts | Pessoas e contas | Personas y cuentas
me | me().name | Who is using the app, or nothing when nobody signed in. | Quem está usando o app, ou nada quando ninguém entrou. | Quien está usando la app, o nada cuando nadie ha entrado.
sign_in | sign_in(person) | From here on, me() is this person. | Daqui em diante, me() é essa pessoa. | De aquí en adelante, me() es esta persona.
sign_up | sign_up(email, password) | Creates an account in Firebase. | Cria uma conta no Firebase. | Crea una cuenta en Firebase.
sign_out | sign_out() | Nobody is signed in anymore. | Ninguém mais está conectado. | Ya no hay nadie conectado.
reset_password | reset_password(email) | Sends an email to choose a new password. | Envia um email para escolher uma nova senha. | Envía un email para elegir una nueva contraseña.
hash_password | hash_password(text) | Scrambles a password, so it can be kept. | Embaralha uma senha, para poder ser guardada. | Cifra una contraseña, para poder guardarla.
check_password | check_password(typed, person.password) | Whether the password is right. | Se a senha está certa. | Si la contraseña es correcta.

# Records online | Registros online | Registros en línea
cloud_list | cloud_list("tasks") | The records of a collection in Firebase. | Os registros de uma coleção no Firebase. | Los registros de una colección en Firebase.
cloud_get | cloud_get("tasks", id) | One record. | Um registro. | Un registro.
cloud_add | cloud_add("tasks", {title: "Hi"}) | Creates a record. | Cria um registro. | Crea un registro.
cloud_change | cloud_change("tasks", id, {done: yes}) | Changes a record. | Muda um registro. | Cambia un registro.
cloud_delete | cloud_delete("tasks", id) | Deletes a record. | Apaga um registro. | Borra un registro.

# Internet and files | Internet e arquivos | Internet y archivos
get | get("https://api.example.com/items") | Asks a service for something. | Pede algo a um serviço. | Pide algo a un servicio.
post | post(address, body: {name: "Ana"}) | Sends something new to a service. | Envia algo novo a um serviço. | Envía algo nuevo a un servicio.
put | put(address, body: item) | Replaces something in a service. | Substitui algo em um serviço. | Reemplaza algo en un servicio.
patch | patch(address, body: {done: yes}) | Changes a part of something in a service. | Muda uma parte de algo em um serviço. | Cambia una parte de algo en un servicio.
remove | remove(address) | Deletes something in a service. | Apaga algo em um serviço. | Borra algo en un servicio.
reply | reply({ok: yes}, 200) | What a route answers. | O que uma route responde. | Lo que responde una route.
save_file | save_file("list.csv", text) | Saves a file where the person chooses. | Salva um arquivo onde a pessoa escolher. | Guarda un archivo donde la persona elija.
read_file | read_file(document) | The text of a file the person chose. | O texto de um arquivo que a pessoa escolheu. | El texto de un archivo que eligió la persona.
copy | copy(text) | Copies a text, to paste somewhere else. | Copia um texto, para colar em outro lugar. | Copia un texto, para pegar en otro lugar.
wait | wait(2) | Waits some seconds. | Espera alguns segundos. | Espera unos segundos.

# Formats and safety | Formatos e segurança | Formatos y seguridad
json | json(answer) | Turns a value into JSON text. | Transforma um valor em texto JSON. | Convierte un valor en texto JSON.
parse_json | parse_json(text) | Reads a JSON text. | Lê um texto JSON. | Lee un texto JSON.
csv | csv(client) | Turns a list into a spreadsheet text. | Transforma uma lista em texto de planilha. | Convierte una lista en texto de hoja de cálculo.
parse_csv | parse_csv(text) | Reads a spreadsheet text as a list. | Lê um texto de planilha como lista. | Lee un texto de hoja de cálculo como lista.
url_encode | url_encode("São Paulo") | Makes a text fit in an internet address. | Faz um texto caber em um endereço da internet. | Hace que un texto quepa en una dirección de internet.
base64 | base64(text) | Writes a text only with letters and numbers, to send it. | Escreve um texto só com letras e números, para enviar. | Escribe un texto solo con letras y números, para enviarlo.
from_base64 | from_base64(text) | Reads a text written in base64. | Lê um texto escrito em base64. | Lee un texto escrito en base64.
sha256 | sha256(text) | A fingerprint of a text, which can't be undone. | Uma impressão digital de um texto, que não dá para desfazer. | Una huella de un texto, que no se puede deshacer.
hmac_sha256 | hmac_sha256(key, text) | A signature that proves who sent a text. | Uma assinatura que prova quem enviou um texto. | Una firma que prueba quién envió un texto.
uuid | uuid() | A long code that never repeats. | Um código longo que nunca se repete. | Un código largo que nunca se repite.
language | if language() is "pt" | The language the app is being shown in. | A língua em que o app está sendo mostrado. | El idioma en que se muestra la app.

# Looks | Visual | Aspecto
color | color: muted | The color of the letters. | A cor das letras. | El color de las letras.
background | background: panel | The color or picture behind. | A cor ou imagem de fundo. | El color o la imagen de fondo.
size | size: 20 | The size of the letters. | O tamanho das letras. | El tamaño de las letras.
weight | weight: 600 | How thick the letters are. | A grossura das letras. | El grosor de las letras.
bold | bold: yes | Thick letters. | Letras em negrito. | Letras en negrita.
italic | italic: yes | Slanted letters. | Letras inclinadas. | Letras inclinadas.
space_inside | space_inside: 20 | The room inside, between the border and what is in it. | O espaço de dentro, entre a borda e o conteúdo. | El espacio de adentro, entre el borde y el contenido.
space_outside | space_outside: 10 | The room outside, around a part. | O espaço de fora, em volta de uma parte. | El espacio de afuera, alrededor de una parte.
gap | gap: 16 | The room between the parts inside. | O espaço entre as partes de dentro. | El espacio entre las partes de adentro.
border | border: 1px solid line | A line around. | Uma linha em volta. | Una línea alrededor.
round | round: 12 | How round the corners are. | O quanto os cantos são arredondados. | Qué tan redondas son las esquinas.
shadow | shadow: yes | A soft shadow. | Uma sombra suave. | Una sombra suave.
align | align: center | Where things stay, from one side to the other. | Onde as coisas ficam, de um lado a outro. | Dónde quedan las cosas, de un lado a otro.
justify | justify: space-between | How the parts share the room. | Como as partes dividem o espaço. | Cómo se reparten el espacio las partes.
grow | grow: 1 | Takes the room that is left. | Ocupa o espaço que sobra. | Ocupa el espacio que sobra.
wrap | wrap: yes | Goes to the next line when it doesn't fit. | Passa para a linha de baixo quando não cabe. | Pasa a la línea de abajo cuando no cabe.
columns | columns: "2fr 1fr" | The columns of a grid. | As colunas de um grid. | Las columnas de un grid.
scroll | scroll: yes | Scrolls inside when it is too long. | Rola por dentro quando é comprido demais. | Se desplaza por dentro cuando es muy largo.
hover | hover | Only while the mouse is over it. | Só enquanto o mouse está em cima. | Solo mientras el mouse está encima.
focus | focus | Only while typing in it. | Só enquanto se digita nele. | Solo mientras se escribe en él.
active | active | Only while it is pressed. | Só enquanto está apertado. | Solo mientras está presionado.
dark | dark | Only in the dark look. | Só no visual escuro. | Solo en el aspecto oscuro.
phone | phone | Only on narrow windows, like a phone. | Só em janelas estreitas, como a de um celular. | Solo en ventanas estrechas, como la de un celular.
accent, panel, page, ink, muted, line, danger, highlight | color: danger | The colors of the app. They follow light and dark. | As cores do app. Elas acompanham o claro e o escuro. | Los colores de la app. Siguen el claro y el oscuro.
mode | mode: dark | Allows only light or only dark. | Permite só o claro ou só o escuro. | Permite solo el claro o solo el oscuro.
tabs | tabs: side | Where the tabs go: top, side or hidden. | Onde ficam as abas: top, side ou hidden. | Dónde van las pestañas: top, side o hidden.
'''


def glossary():
    """[(name of the group in each language, [(word, example, explanations)])]"""
    out = []
    for line in GLOSSARY.strip().splitlines():
        if line.startswith("# "):
            out.append(([x.strip() for x in line[2:].split(" | ")], []))
        elif line:
            word, example, *said = [x.strip() for x in line.split(" | ")]
            assert len(said) == 3, line
            out[-1][1].append((word, example, said))
    return out
