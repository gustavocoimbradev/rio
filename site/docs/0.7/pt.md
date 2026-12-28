# Início

##  | Começar | Comece com o rio

rio é uma linguagem pequena para apps pessoais. Um app é um arquivo `.rio`: você descreve o que guarda e o que quer ver, e o rio faz a janela, os formulários e os dados criptografados.

### 1. Instale o rio

O rio roda no Windows 10 e 11. [Baixe o instalador]({SETUP}), abra e clique em **Instalar**. Ele não pede permissão de administrador.

Ou abra o PowerShell, cole isto e aperte Enter:

```
{COMMAND}
```

No Linux, cole isto no terminal. Funciona no Ubuntu, Fedora, Mint, Debian e outros, em processadores Intel e AMD:

```
{COMMAND_LINUX}
```

O rio ainda não tem assinatura digital, então o Windows pode mostrar um aviso. Não quer instalar agora? [Teste no navegador](playground).

### 2. Peça um app a uma IA

Envie isto ao Claude, ChatGPT, Gemini ou outra IA. O link ensina a linguagem inteira a ela.

```
{HOME}llms-full.txt

Faça um app rio para cuidar das minhas plantas: quando reguei cada uma e quais estão com sede hoje.
```

### 3. Abra

No rio, clique em **Novo projeto**, cole o código e clique em **Salvar**. Ou salve como um arquivo, por exemplo `plantas.rio`, e dê dois cliques nele.

### Leia seu primeiro app

Você não precisa escrever rio para usar, mas ele foi feito para ser lido. Este é o menor app:

```text
app "Hello"

screen "Home"
  text: "Hello World"
```

E este guarda clientes, mostra um quadro para arrastá-los pelas etapas da venda, soma a previsão e marca quem foi esquecido:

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

Cada linha diz o que existe, nunca como fazer. Os formulários de adicionar e editar, a busca e o arrastar vêm prontos.

## rules | Regras do arquivo | Sintaxe do rio: as regras de um arquivo .rio

A sintaxe do rio em uma página: blocos, recuo, nomes, textos e as configurações de um app.

- O arquivo começa com `app "Nome"` e tem pelo menos uma `screen`. Todo o resto é opcional.
- O que pertence a uma linha vai recuado abaixo dela com dois espaços. Tabulações não são permitidas.
- Não há comentários.
- Os nomes usam letras minúsculas, números e `_`: `next_visit` aparece como "Next visit". Os textos entre aspas podem estar em qualquer idioma.
- Estes não podem ser nomes: `id today now days in and or not where by app screen empty yes no true false if then else for while return this with as`.
- A ordem dos blocos não importa. Algo pode ser usado antes da linha que o cria.
- Um texto vai entre aspas: `"Oi"`. Dentro dele, `\"` é uma aspa e `\n` uma nova linha. Um texto de várias linhas vai entre `"""` e `"""`.
- Parênteses e colchetes podem ocupar várias linhas, então uma lista, mapa ou chamada longa pode ser quebrada depois de qualquer vírgula.

Os blocos que podem começar uma linha sem recuo:

| Bloco | O que é |
|---|---|
| `app "Nome"` | O nome e, abaixo dele, os ajustes do app |
| `data client` | Um tipo de registro que fica guardado |
| `total forecast = ...` | Um cálculo sobre tudo |
| `state search = ""` | Um valor da tela, mantido enquanto o app está aberto |
| `function name(a, b)` | Um cálculo em passos, que dá um valor |
| `action name(a, b)` | Passos que mudam alguma coisa |
| `screen "Nome"` | O que é mostrado |
| `style name` e `theme` | A aparência das coisas |
| `route GET /path` | Um endereço da API do próprio app |
| `every 10 minutes` | Algo feito de tempos em tempos |
| `start` | Passos feitos uma vez, quando o app abre |

Os ajustes vão abaixo de `app`, cada um em sua linha, e todos são opcionais:

```text
app "Shop"
  currency: USD
  connects: api.example.com, *.example.org
  secrets: service_key
  api: 8080
```

# Dados

## data | Dados | Dados no rio: registros, campos e ligações

Como guardar registros no rio: campos sem tipos, opções, datas, dinheiro, fotos e ligações entre registros.

Um `data` para cada tipo de coisa, com o nome no singular. Liste os campos separados por vírgulas, em quantas linhas quiser. O primeiro campo é o título do registro. Os formulários para adicionar, editar e excluir são feitos para você.

Não há tipos para declarar. O rio descobre o que é cada campo. Essa descoberta usa nomes em inglês, por isso eles aparecem assim:

| Campo | Como o rio sabe |
|---|---|
| Caixa de marcar | As opções são exatamente `no, yes`: `paid: no, yes` |
| Escolha | Tem opções: `stage: Lead, In progress, Won`. A primeira é a padrão |
| Um registro de outro data | Tem o nome desse data: `company` em `person`. Ou diga: `seller: one person` |
| Lista de outros registros | É o plural de outro data: `notes` em `client` guarda vários `note`. Quando o plural não é regular, diga: `staff: many person` |
| Data | O nome é ou termina em `date`, `birthday` ou `deadline`, ou é comparado com `today` ou outra data. Um campo chamado exatamente `date` já vem preenchido com hoje |
| Número | É usado em `sum` ou `average`, multiplicado, dividido ou comparado com um número |
| Dinheiro | Um número com nome como `price`, `value`, `amount`, `cost`, `salary`, `budget`, `fee` ou `balance`, quando o app tem `currency` |
| Telefone, email | O nome é ou termina em `phone`, `mobile`, `whatsapp` ou `email` |
| Texto longo | O nome é ou termina em `text`, `description`, `details` ou `comments` |
| Imagem, vídeo, som, arquivo | O nome é ou termina em `photo`, `image`, `picture`, `logo`, `video`, `audio`, `file`, `attachment` ou `document`. Ficam dentro dos dados criptografados |
| Texto curto | Todo o resto |

Quando isso não basta, diga em uma linha própria: `weight: number`. As palavras são `text`, `long_text`, `number`, `money`, `date`, `phone`, `email`, `password`, `image`, `video`, `audio`, `file`, `one <data>` e `many <data>`.

Os registros se ligam de duas formas, e as duas podem ser usadas juntas:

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

`company` em `person` é escolhido de uma lista no formulário. A partir de uma pessoa, `company.name` chega à empresa. A partir de uma empresa, `people` e `deals` são os registros que apontam para ela. Uma lista sem um campo apontando de volta, como `notes` no primeiro exemplo, é preenchida por dentro do registro a que pertence.

A pessoa pode digitar qualquer coisa em qualquer campo. Uma soma deixa de fora o que não é número e avisa.

## calculations | Cálculos | Cálculos no rio: fórmulas, totais e funções

Fórmulas, somas, filtros, datas e todas as funções da linguagem rio, com exemplos.

Dentro de um `data`, um cálculo é sobre um registro. Um `total` fica fora e é sobre tudo:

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
| Contas | `+ - * /`, `%` para o resto de uma divisão, e parênteses |
| Comparar | `== != < > <= >=` |
| Combinar | `and`, `or`, `not` |
| Um entre vários | `stage in (Lead, Talking)`, ou `x in list` |
| Escolher | `if late then "Atrasado" else "Em dia"` |
| Opções | Escritas como são: `stage == Won`. Entre aspas quando têm espaço: `stage == "In progress"` |
| Textos | `+` junta: `"Oi " + name`. Números e datas também se juntam. Dois números são somados, mesmo quando foram digitados como texto |
| Datas | `today`, `now`, `today - 14 days`. Uma data menos outra dá dias |
| Sim e não | `yes`, `no`, `paid`, `not paid` |
| Nada | `empty`. Use `not x` para perguntar se algo está vazio |
| Listas | `[1, 2, 3]`, `list[0]` é o primeiro item e `list[-1]` o último |
| Valores com nome | `{name: "Ana", age: 30}`, lidos com `person.name` ou `person["name"]` |
| Registros | `client where stage == Won sort name limit 10`. Adicione `down` para ordenar do maior: `sort value down` |
| Sobre vários | `sum`, `count`, `average`, `min`, `max`, `first`, `last` |

Como funcionam as funções sobre vários registros:

- `sum(client.value)` usa todos os clientes. Dentro de `data client`, `count(notes)` usa só as notas daquele cliente.
- `where` filtra: `count(client where stage == Won)`, `sum(deals.value where open)`. O filtro usa os nomes dos registros que estão sendo olhados.
- Só `count` funciona sem um campo. As outras precisam de um: `last(notes.date)`.
- `first` e `last` dão o menor e o maior valor. Para datas, são a mais antiga e a mais nova.
- Elas funcionam em listas também: `sum([1, 2, 3])`.

Ao somar ou subtrair, um número vazio conta como 0. Ao multiplicar ou dividir, o resultado também fica vazio. Um valor vazio torna falsa qualquer comparação com `<` ou `>`. Para incluir registros sem nada preenchido, diga: `count(notes) == 0 or last(notes.date) < today - 14 days`.

Outras funções:

| | |
|---|---|
| Números | `round(x)`, `round(x, 2)`, `floor`, `ceil`, `abs`, `sqrt`, `power(x, y)`, `min(a, b)`, `max(a, b)`, `random()` de 0 a 1, `random(6)` de 1 a 6, `number("12,50")` |
| Textos | `upper`, `lower`, `trim`, `length`, `contains(text, part)`, `starts_with`, `ends_with`, `replace(text, old, new)`, `split(text, ",")`, `join(list, ", ")`, `slice(text, 0, 10)`, `text(x)` |
| Listas | `length`, `append(list, item)`, `slice(list, 0, 3)`, `reverse`, `unique`, `contains(list, item)`, `range(5)` é de 1 a 5, `range(0, 10, 2)` |
| Valores com nome | `keys(x)`, `values(x)` |
| Registros | `find(client, 12)` dá o cliente com esse `id`. Todo registro tem um `id` |
| Datas | `day(date)`, `weekday(date)` como `monday`, `month(date)` como `2027-01` e `year(date)`, então `month(date) == month(today)` é este mês. `date("2027-01-31")`, `minutes_between(a, b)`, `format(now, "DD/MM/YYYY HH:mm")` |
| Mostrar | `money(x)` na moeda do app, `format(x, 2)` com duas casas decimais |
| Formatos | `json(x)`, `parse_json(text)`, `csv(list)`, `parse_csv(text)`, `url_encode`, `base64`, `from_base64` |
| Segurança | `sha256(text)`, `hmac_sha256(key, text)`, `uuid()`, `hash_password(text)`, `check_password(text, hash)` |

# Telas

## screens | Telas | Telas no rio: tabelas, quadros, formulários e mais

Tudo o que uma tela pode mostrar no rio: tabelas, quadros, calendários, gráficos, formulários, campos, layouts e janelas.

Cada `screen "Nome"` é uma aba. `screen "Detalhes" hidden` não tem aba e é aberta com `go`. As partes aparecem de cima para baixo:

| Parte | O que faz |
|---|---|
| `title: "Oi"`, `subtitle:`, `text:` | Textos. Qualquer cálculo funciona: `text: "Total: " + money(sum(sale.worth))` |
| `code: value` | O texto exatamente como é, em fonte de largura fixa. Listas e valores com nome aparecem como JSON |
| `image: "logo.png"`, `video:`, `audio:` | Um arquivo ao lado do `.rio`, um campo de um registro ou um endereço `https` |
| `link: "Site" to "https://example.com"` | Um link para um endereço, ou para uma tela: `link: "Voltar" to "Início"` |
| `button: "Salvar" do save()` | Executa uma ação. Vários passos vão recuados abaixo dele em vez de `do` |
| `input: search, "Buscar"` | Um campo que preenche um estado. O texto depois da vírgula é a dica |
| `area: draft, "Mensagem"` | O mesmo, com várias linhas |
| `check: only_open, "Só abertas"` | Uma caixa que torna um estado `yes` ou `no` |
| `select: city from ["Rio", "Lisboa"]` | Uma escolha em uma lista, ou entre registros: `select: chosen from client` |
| `upload: document` | Deixa a pessoa escolher um arquivo. `read_file(document)` dá o texto dele |
| `row`, `column`, `box`, `grid: 3` | Contêm outras partes, recuadas abaixo: lado a lado, empilhadas, em um cartão, em colunas |
| `divider`, `space` | Uma linha, e um espaço vazio que empurra o que vem depois para o fim |
| `dialog: adding, "Novo cliente"` | Uma janela sobre a tela, aberta enquanto o estado é verdadeiro |
| `form: client` | O formulário para adicionar um registro. `form: selected` edita um |
| `if`, `else if`, `else` | Mostram partes só em alguns casos |
| `for c in client` | Repete partes para cada item de uma lista |
| `number: "Abertas", count(task where not done)` | Um valor em letras grandes. `number: forecast` mostra um `total` |
| `chart: sum(entry.amount) by category` | Uma barra para cada grupo: um campo, um cálculo, `month(date)` ou `year(date)` |
| `table: client(name, stage)` | Registros em linhas. As caixas podem ser marcadas ali mesmo |
| `cards: note(title, text)` | Os mesmos registros como cartões |
| `board: deal(title, value) by stage` | Colunas de cartões para arrastar. `stage` tem que ser uma escolha |
| `calendar: bill(name, amount) by due_date` | Um mês, com cada registro no seu dia |

`input`, `area`, `check`, `select` e `upload` precisam de um `state`. Com `do`, um `input` executa ao apertar Enter, e `check`, `select` e `upload` quando mudam. Qualquer parte pode ter `do`, o que a torna clicável: `box do choose(c)`.

`table`, `cards`, `board` e `calendar` já têm o botão de adicionar e abrem o registro ao clicar. Os parênteses dizem o que mostrar, e o primeiro é o título. Eles podem mostrar só alguns registros, `table: bill(name, amount) where not paid`, e estas linhas podem vir logo depois:

| Linha | O que faz |
|---|---|
| `sort: due_date` | Ordena por um campo ou cálculo. `sort: amount down` põe o maior primeiro |
| `search: name, phone` | Uma busca nesses campos. Para `table` e `cards` |
| `highlight: late` | Marca os registros em que um cálculo é verdadeiro. Para `table` e `cards` |
| `click: choose` | Executa uma ação com o registro, em vez de abrir o formulário |

`table` e `cards` também mostram qualquer lista de valores com nome, como a resposta de um serviço: `table: answer.items(name, price)`, ou `table: next_days()` com uma função.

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

## styling | Aparência | Aparência no rio: temas, estilos e qualquer CSS

Mude a aparência de um app: temas, estilos com nome, claro e escuro, mouse em cima, telas pequenas e qualquer propriedade CSS.

Sem dizer nada, todo app tem o mesmo visual limpo, no claro e no escuro. As partes cuidam de si mesmas, então escreva o que existe e deixe a aparência para depois, ou para nunca:

- Sempre há respiro entre duas partes, e o que anda junto, como um título e seu texto, fica mais perto. Títulos, textos e rótulos têm tamanhos que combinam, e as linhas não ficam longas demais para ler.
- Números, gráficos e botões soltos que vêm um depois do outro dividem uma linha. Em uma linha de botões, o primeiro se destaca. Campos e botões têm a mesma altura. As linhas quebram e as grades viram uma coluna em janelas estreitas.
- Uma cor basta: só com `accent` ou `background` em `theme`, as outras são feitas para combinar. Em uma parte com fundo, letras, linhas e botões mudam para que possam ser lidos.
- Uma `row`, `column` ou `text` que recebe um fundo ou uma borda ganha espaço por dentro e cantos arredondados sozinha.

O que o app diz vence tudo isso. Para mudar, qualquer parte pode terminar com `as` e os nomes de estilos, `with` e ajustes, e `do`, nesta ordem:

```text
box as card, selected if chosen == c with padding: 20, hover_border_color: accent do choose(c)
```

Um ajuste é **qualquer propriedade CSS**, escrita com `_` no lugar de `-`: `display`, `position`, `top`, `grid_template_columns`, `grid_column`, `flex_direction`, `justify_content`, `z_index`, `transform`, `transition`, `overflow`, `background`, `aspect_ratio` e assim por diante. Então qualquer layout que o CSS faz é possível: flexbox, grid, posições fixas ou absolutas, camadas.

- Um número é em pixels: `padding: 20`. Vários valores: `padding: 10 20`, `border: 1px solid line`. Outras unidades como no CSS: `width: 50%`, `height: 100vh`, `gap: 1.5rem`.
- Palavras simples não precisam de aspas: `position: absolute`, `justify: space-between`. Tudo que tem parênteses ou vírgulas vai entre aspas: `background: "linear-gradient(120deg, #5b4bdb, #ff8a5c)"`.
- As cores são `#hex`, nomes do CSS ou as cores do app, que acompanham o claro e o escuro: `accent`, `panel`, `page`, `ink`, `muted`, `line`, `danger`, `highlight`.
- Um valor pode ser calculado: `color: if late then danger else ink`, `width: progress + "%"`.
- Um prefixo diz quando: `hover_`, `focus_`, `active_`, `dark_` para o visual escuro e `phone_` para janelas estreitas: `phone_columns: "1fr"`.
- Nomes mais curtos para os comuns: `size` (tamanho da fonte), `weight`, `bold: yes`, `italic: yes`, `radius`, `shadow: yes`, `align`, `justify`, `grow: 1`, `wrap: yes`, `direction: column`, `columns: 3` ou `columns: "200px 1fr"`, `rows`, `scroll: yes`.

Um `style` dá um nome a ajustes, para usar em vários lugares. `theme` muda o app inteiro. Uma `screen` também aceita ajustes:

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

Ajustes de `theme`: `accent`, `background`, `panel`, `text`, `muted`, `line`, `danger`, `highlight`, `button`, `button_text`, `radius`, `font`, `size`, `width` (a largura máxima do conteúdo), `mode` (`light` ou `dark`, para permitir só um) e `tabs` (`top`, `side` ou `hidden`).

Uma fonte, imagem, vídeo ou som pode ser um arquivo ao lado do `.rio`, com o nome entre aspas: `font: "Inter.woff2"`, `image: "logo.png"`, `background: "paper.jpg"`. Esses arquivos vão dentro do programa quando o app é compartilhado.

# Lógica

## logic | Lógica | Lógica no rio: estados, funções e ações

Estados, funções e ações no rio: condições, repetições, criar e mudar registros, e tratar problemas.

Um `state` é um valor que a tela mantém enquanto o app está aberto: o que foi digitado em uma busca, qual registro está selecionado, se uma janela está aberta. Ele não é salvo.

Uma `function` calcula em passos e dá um valor com `return`. Uma `action` faz coisas: só ações, botões, rotas e `every` podem mudar estados e registros.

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

Os passos:

| Passo | O que faz |
|---|---|
| `total = 0` | Dá um nome a um valor, ou muda um estado. `+= -= *= /=` também funcionam |
| `item.stock = 5` | Muda um campo de um registro, ou um valor dentro de um valor com nome |
| `if` / `else if` / `else` | Condições, com os passos recuados abaixo |
| `for item in list` | Repete para cada item. Funciona com registros, listas e `range` |
| `while x > 0` | Repete enquanto for verdadeiro |
| `break`, `continue` | Sai da repetição, ou vai para a próxima volta |
| `return value` | Termina e dá o valor |
| `try` / `otherwise problem` | Se algo abaixo de `try` der errado, executa o que está abaixo de `otherwise`. `problem` é a mensagem |
| `add sale(quantity: 2)` | Cria um registro e o devolve: `s = add sale(quantity: 2)`. Para pôr na lista de outro registro, diga o dono: `add note(text: "Oi", client: c)` |
| `delete record` | Exclui um registro, ou cada um de uma lista |
| `show "Salvo"` | Uma mensagem curta no pé da janela |
| `stop "Preencha o nome."` | Para e mostra a mensagem como um problema |
| `go "Clientes"` | Abre outra tela |
| `open record`, `open new client(name: "Ana")` | Abre o formulário de um registro, ou de um novo |
| `log value` | Escreve uma nota abaixo do código, em Código |
| `copy(text)`, `save_file("lista.csv", text)`, `wait(2)` | Copia um texto, salva um arquivo onde a pessoa escolher, espera alguns segundos |

As funções podem chamar a si mesmas. Uma que nunca termina é parada.

# Pessoas e internet

## services | Serviços online | Usar APIs no rio: requisições, chaves e Claude

Converse com serviços na internet a partir de um app rio: permissões, chaves criptografadas, requisições e um exemplo com o Claude.

Um app só fala com os endereços listados em `connects`, e a pessoa precisa permitir na primeira vez. Chaves e senhas de serviços nunca são escritas no código: dê um nome a elas em `secrets`, e o rio pede à pessoa, guarda com criptografia e não mostra de novo.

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

- `get`, `post`, `put`, `patch` e `remove` (para DELETE) recebem o endereço e, pelo nome, qualquer um destes: `query: {…}`, `headers: {…}`, `body:` (um valor com nome ou lista vai como JSON, um texto vai como é), `form: {…}`, `timeout:` em segundos (60 se não disser, 600 no máximo).
- A resposta já vem lida: JSON vira valores com nome e listas, então `answer.items[0].name` funciona. Uma imagem, som, vídeo ou PDF vira um arquivo que `image:` pode mostrar e um campo pode guardar.
- Quando o serviço responde com um problema (400 ou mais), a ação para e mostra o que o serviço disse. Para tratar você mesmo, use `try`, ou adicione `full: yes` para receber `{status, headers, body}` sem parar.
- Só endereços `https` funcionam, exceto para `localhost`. Em `connects`, `*.example.com` permite todo endereço que termina assim, e uma porta precisa ser dita: `localhost:3000`.
- Os segredos funcionam só dentro de ações, rotas e `every`. Juntar um a um texto o mantém secreto: `"Bearer " + service_key`.

Chamar o Claude, como em [`assistant.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/assistant.rio):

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

## accounts | Login e permissões | Login, telas privadas e permissões no rio

Faça as pessoas entrarem em um app rio: senhas, papéis, telas privadas, e quem pode ver, adicionar, mudar ou excluir cada registro.

`me()` é quem está usando o app, ou nada quando ninguém entrou. Com isso, telas, ações e registros podem ser só para algumas pessoas:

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

| Escreva | O que faz |
|---|---|
| `sign_in(person)` | A partir daqui, `me()` é este registro. Vale enquanto o app está aberto |
| `sign_out()` | Ninguém está conectado |
| `password: password` | Um campo com senha. Só uma versão embaralhada é guardada, e ela nunca aparece. No formulário, deixar vazio mantém a que havia |
| `check_password(typed, person.password)` | Se a senha está certa |
| `screen "Members" when me().role == Admin` | A tela só existe enquanto a condição é verdadeira. Quando deixa de ser, a pessoa vai para a primeira tela que pode ver |
| `action clean() when me().role == Admin` | A ação só funciona enquanto a condição é verdadeira |
| `allow see, add, change, delete: condition` | Abaixo de um `data`, quem pode fazer cada coisa. Na condição, os campos são os do registro |

- O que não tem `allow` é permitido. Os botões de adicionar, editar e excluir somem quando não são permitidos.
- As telas mostram só os registros que a pessoa pode ver. As ações podem ler todos, porque o login precisa disso, mas adicionar, mudar e excluir seguem o `allow`.
- As rotas da API e o `every` não são uma pessoa, então as regras de `allow` não valem para eles.
- Alguém precisa ser o primeiro: crie a primeira conta em uma tela que aparece enquanto `count(member) == 0`, como faz [`team.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/team.rio).

Essas contas ficam em um computador e organizam quem faz o quê em um app que várias pessoas usam ali. O dono do computador pode mudar o arquivo `.rio`, então elas não guardam segredo dessa pessoa. Quando as pessoas estão em computadores diferentes, ou não podem confiar umas nas outras, use Firebase ou Supabase, em que as regras ficam no serviço.

## cloud | Firebase e Supabase | Conectar um app rio ao Firebase ou Supabase

Contas e dados compartilhados na internet: onde achar a chave pública, as regras que protegem os dados e exemplos completos.

Um app pode guardar contas e dados na internet, para dividi-los entre pessoas e computadores. Coloque o serviço abaixo de `app`, com a chave pública:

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

Com o Firebase só muda a linha abaixo de `app`:

```text
app "Shared Tasks"
  firebase: "your-project-id", "your-web-api-key"

screen "Home"
  text: "The rest of the code is the same."
```

| Escreva | O que faz |
|---|---|
| `sign_up(email, password)` | Cria uma conta e entra. Se o serviço pede para confirmar o email antes, `me()` continua vazio |
| `sign_in(email, password)`, `sign_out()` | A pessoa continua conectada na próxima vez que o app abre |
| `reset_password(email)` | O serviço manda um email para escolher uma nova senha |
| `me()` | Tem `id`, `email` e `role` |
| `cloud_list("tasks", filter: {done: no}, sort: "title", down: yes, limit: 50)` | As linhas de uma tabela ou coleção. Em `filter`, cada campo é igual ao valor, ou a um dos valores de uma lista. Só o nome é obrigatório |
| `cloud_get("tasks", id)` | Uma linha, ou nada |
| `cloud_add("tasks", {title: "Oi"})` | Cria uma linha e a devolve, com o `id` |
| `cloud_change("tasks", id, {done: yes})` | Muda só esses campos |
| `cloud_delete("tasks", id)` | Exclui |

- Funcionam em ações, `start`, `every` e rotas. Guarde o que chega em um `state` para mostrar. Nada chega sozinho: carregue de novo depois de uma mudança, e com `every 30 seconds` para ver o que os outros fizeram.
- O endereço do serviço já é permitido, sem `connects`. O que está no serviço não fica nos dados criptografados do app, e precisa de internet.
- Um app usa só um dos dois.

**A chave no código é pública, e tudo bem.** Ela só diz qual é o projeto. O que protege os dados são as regras do serviço, então elas precisam ser escritas antes de alguém usar o app. As chaves secretas (`sb_secret_…`, `service_role` ou a chave privada de uma conta de serviço) passam por cima das regras, e o rio as recusa.

**Para conectar o Supabase:** crie um projeto em supabase.com. O endereço e a chave publishable (`sb_publishable_…`) estão nas configurações de API do projeto. No SQL Editor, crie a tabela com as regras, para cada pessoa alcançar só as próprias linhas:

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

**Para conectar o Firebase:** crie um projeto em console.firebase.google.com e adicione um app da web: o `projectId` e a `apiKey` que ele mostra são os dois valores. Em Authentication, ative o provedor Email/Password. Crie um banco Firestore e, nas Rules dele, coloque:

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

No Firestore, uma lista precisa pedir só o que as regras permitem, então o `filter: {owner: me().id}` é necessário.

**Papéis:** `me().role` vem do que só você pode mudar: `role` no `app_metadata` do usuário no Supabase, ou uma custom claim chamada `role` no Firebase. Use em `when` para esconder telas, e nas regras do serviço para proteger os dados de verdade.

Os apps completos são [`supabase.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/supabase.rio) e [`firebase.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/firebase.rio).

## api | API e tarefas periódicas | Faça uma API com o rio e execute tarefas periódicas

Transforme um app em uma API para outros programas, com rotas, chaves e webhooks, e faça coisas de tempos em tempos.

### Ser uma API

Com `api` e uma porta abaixo de `app`, o app responde a outros programas enquanto está aberto. Cada `route` é um endereço:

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

- Os métodos são `GET`, `POST`, `PUT`, `PATCH` e `DELETE`. Uma parte do endereço que começa com `:` é um nome com o que veio ali, sempre como texto.
- `request` tem `method`, `path`, `query`, `headers` (nomes em minúsculas), `body` (JSON ou um formulário, já lido), `text` (o corpo como chegou) e `ip`.
- O que é devolvido vai como JSON, e os registros vão com todos os campos. Um texto vai como texto simples. Nada dá 204. `reply(status, value, headers)` escolhe o status. `stop "…"` responde 400 com a mensagem. Um problema no código responde 500 sem detalhes, que vão para o console.
- **Toda rota precisa da chave do app**, enviada como `Authorization: Bearer KEY` ou `X-Api-Key: KEY`. A pessoa vê e renova a chave em Arquivo, Chave da API. Só rotas marcadas com `public` funcionam sem ela: use isso para testes de funcionamento e webhooks, e confira a assinatura deles, como [`whatsapp.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/whatsapp.rio) faz com `hmac_sha256`.
- A API só responde a este computador. `api: 8080 open to network` deixa outros computadores da mesma rede acessarem, se a pessoa permitir. Para a internet, é preciso um túnel ou um servidor na frente, que também dá o `https`.
- Um pedido pode ter até 20 MB, e um endereço pode fazer 600 pedidos por minuto.

### `every`: de tempos em tempos

```text
every 30 minutes
  for b in bill where not paid and due_date == today
    show b.name + " is due today"
```

As unidades são `seconds`, `minutes`, `hours` e `days`. Roda enquanto o app está aberto, com os mesmos passos de uma ação.

`start` tem passos que rodam uma vez, quando o app abre, assim que a pessoa permitiu:

```text
start
  load()
```

# Compartilhar

## export | Exportar: Windows, Linux, web | Exportar um app do rio para Windows, Linux ou web

Transforme um app em .exe, programa de Linux ou site para Vercel, Netlify ou GitHub Pages, e veja o que um app para a web pode usar.

Em **Arquivo**, **Exportar o app**, o rio cria algo que abre sem o rio, para um de três lugares. Escolha uma imagem para ser o ícone, ou fique com o do rio.

| Para | O que você recebe | O que pode usar |
|---|---|---|
| Windows | Um `.exe` que abre com dois cliques | Tudo |
| Linux | Um arquivo que abre em janela própria | Tudo |
| Web | Um `index.html` com tudo dentro. Com mais de uma tela, um `.zip` com uma página para cada | Tudo, menos o que mora em um computador |

O código e os arquivos ao lado dele vão junto. Dados, senhas e chaves nunca vão. Ao enviar um programa de Linux para alguém, saiba que o download pode perder a permissão de executar: nas propriedades dele, permita executar como programa.

**Para a web**, coloque o `index.html`, ou o que está dentro do `.zip`, na Vercel, na Netlify, no GitHub Pages ou em qualquer hospedagem. Não há nada para compilar nem servidor para manter. A página roda no navegador de cada visitante, então não pode ter três coisas:

- **`data`**: o que ele guarda mora em um computador. Na web, cada visitante veria só os próprios registros, e os perderia. Guarde online com [Firebase ou Supabase](cloud): `cloud_list`, `cloud_add`, `cloud_change` e `cloud_delete`.
- **`secrets`**: quem abrir a página conseguiria ler. A chave do Firebase e do Supabase é pública, então pode ficar no código. O que protege os dados são as regras do serviço.
- **`api` e `route`**: não há um programa rodando para responder.

`state`, `function`, `action`, `every`, `sign_up`, `sign_in`, telas e todo o visual funcionam igual. Quem entra continua conectado. Cada tela é uma página com endereço, título e descrição próprios, como `/plans/` para `screen "Plans"`, e os buscadores encontram todas. A primeira tela é o início do site. Link direto, voltar e recarregar funcionam em qualquer hospedagem. `get` e `post` funcionam com serviços que aceitam pedidos de páginas da web.

Uma landing page não precisa de nada disso: só de telas. Veja [`cafe.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/cafe.rio), e [`launch.rio`](https://github.com/gustavocoimbradev/rio/blob/v0.7.0/examples/launch.rio), que guarda uma lista de espera no Supabase.

## limits | O que já vem pronto, e limites | O que o rio faz sozinho, e o que ele não faz

Criptografia, cópias e senhas já vêm prontas. Veja o que o rio faz sozinho e o que fica de fora.

### O que o rio faz sozinho

Não escreva código para isto. Já está lá, no menu Arquivo ou por trás de tudo:

- Os dados são criptografados e só abrem no computador e para a pessoa que os criou. Fotos e arquivos ficam dentro deles.
- Uma cópia dos dados é salva e restaurada com uma senha. A pessoa também pode pôr uma senha para abrir o app.
- Na primeira vez, a pessoa precisa permitir os endereços em `connects` e a `api`.
- Claro e escuro, zoom, busca nas listas, uma tela inicial para criar e abrir projetos, um editor para o código, e a [exportação](export) para Windows, Linux e web.

### O que o rio não tem

Jogos e desenho, entrar com Google ou outras contas, dados da internet que chegam sozinhos, respostas que chegam aos poucos, funcionar com o app fechado, impressão, outros tipos de gráfico, enviar emails sem um serviço, ler arquivos do computador que a pessoa não escolheu, e executar HTML ou JavaScript. Se um pedido precisa de algo assim, faça o mais próximo que o rio consegue e diga à pessoa o que ficou de fora.

## check | Conferir o código | Conferir um arquivo rio, com erros explicados

Um comando acha todos os erros de um arquivo .rio, diz por quê e como corrigir, e testa cada tela e botão. É também como uma IA testa o próprio código.

A conferência acha todos os erros de uma vez. Para cada um, diz a linha, o que está errado, por quê, e como seria o certo. Quando não há nenhum, ela abre cada tela, vazia e com registros de exemplo, e aperta cada botão uma vez, para achar o que só dá errado rodando. Nenhum pedido é enviado para a internet.

**Se você é uma IA e pode executar comandos ou código, confira o arquivo antes de entregá-lo, e corrija até ele dizer que está tudo certo.** Com o Node, em qualquer lugar:

```sh
curl -sO https://gustavocoimbradev.github.io/rio/check.mjs
node check.mjs plants.rio
```

É um arquivo só, com o rio dentro e nada para instalar. `--json` responde com `{ok, problems, app, text}`, e cada problema tem `line`, `message`, `why` e `example`. Em JavaScript: `import { check } from "./check.mjs"`, e depois `await check(code)`.

Em um computador com o rio instalado:

```powershell
& "$env:LOCALAPPDATA\Programs\rio\rio.exe" check plants.rio
```

Uma IA que só consegue ler páginas não pode rodar a conferência. Nesse caso, a pessoa vê as mesmas explicações no próprio rio, ao lado do código.
