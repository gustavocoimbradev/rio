# Início

##  | Começar | Começar com o rio: faça seu primeiro app com IA

Um app é um arquivo `.rio`. Uma IA escreve, você abre, e ele roda em janela própria.

### 1. Instale o rio

**Windows 10 ou 11:** [baixe o instalador]({SETUP}) e clique em **Instalar**. Ou cole isto no PowerShell:

@code

**Linux:** cole isto no terminal:

@code

O Windows pode mostrar um aviso, porque o rio ainda não tem assinatura digital. Para testar antes, use o [playground](playground).

### 2. Peça a uma IA

Envie isto ao Claude, ChatGPT, Gemini ou outra IA. O link ensina a linguagem inteira a ela.

```text
{HOME}llms-full.txt

Faça um app em rio para cuidar das minhas plantas: quando reguei cada uma e quais estão com sede hoje.
```

### 3. Abra o app

No rio, clique em **Novo projeto**, abra a aba **Código**, cole o código e clique em **Salvar**. Ou salve como `plantas.rio` e dê dois cliques.

### Sem código

A aba **Editor** faz um app com o mouse. À esquerda fica tudo o que dá para colocar: arraste para o app ou clique. Clique em uma parte do app para mudar o que ela diz, o que faz ao clicar e a aparência. **Telas**, **Dados** e **Ações** também ficam à esquerda. O Editor escreve o mesmo arquivo `.rio`, e a aba **Código** mostra ele.

### Um app completo

Este guarda gastos, soma, mostra um gráfico e muda os registros. Abra no playground e mude o que quiser.

```text
app "Meu Dinheiro"
  currency: BRL

memory
  list gasto
    descricao
    valor: money
    dia: date
    tipo: "Casa" "Mercado" "Lazer"
    pago: yes or no

  total total_gasto = sum(gasto.valor)
  total a_pagar = sum(gasto.valor where not pago)
  temporary busca = ""

display
  screen "Início"
    title: "Meu Dinheiro"
    row
      number: "Total gasto" total_gasto as destaque
      number: "A pagar" a_pagar
    chart: sum(gasto.valor) by tipo

  screen "Gastos"
    row
      field: busca "Buscar"
      button: "Limpar" do limpar()
      button: "Pagar tudo" do pagar_tudo()
    table: gasto where contains(descricao, busca)
      show: descricao valor dia tipo pago
      sort: dia down

logic
  action limpar()
    busca = ""

  action pagar_tudo()
    for each item in gasto where not pago
      item.pago = yes
    show "Tudo pago!"

design
  app
    accent: #5b4bdb

  button
    round: 20

  destaque
    space_inside: 24
    background: panel
```

| Bloco | Neste app |
|---|---|
| [`memory`](data) | Os gastos, os dois [totais](calculations) e o que é digitado na busca |
| [`display`](screens) | Duas telas: uma com os números e o gráfico, outra com a tabela |
| [`logic`](logic) | O que os dois botões fazem |
| [`design`](styling) | A cor principal, os botões arredondados e a aparência de `destaque` |

Os formulários para adicionar e editar, as abas e a criptografia vêm sozinhos.

## structure | Estrutura do arquivo | Sintaxe do rio: a estrutura de um arquivo .rio

Um arquivo é feito de blocos. Só `app` e uma `screen` são obrigatórios.

@code

### Blocos

Um app tem até quatro blocos, e cada coisa tem o seu lugar:

| Bloco | O que vai nele |
|---|---|
| `app "Nome"` | O nome e os ajustes do app |
| `memory` | O que o app guarda |
| `display` | As telas |
| `logic` | O que o app faz |
| `design` | A aparência. Veja [Aparência](styling) |

Dentro de `memory`:

| Escreva | O que é |
|---|---|
| `list client` | Registros que ficam salvos. Veja [Listas e campos](data) |
| `total sold = ...` | Um cálculo sobre tudo. Veja [Cálculos](calculations) |
| `temporary search = ""` | Um valor mantido só enquanto o app está aberto. Veja [Lógica](logic) |

Dentro de `display`, cada `screen "Nome"` é uma aba. Veja [Telas](screens).

Dentro de `logic`:

| Escreva | O que é |
|---|---|
| `action name(a)` | Passos que mudam alguma coisa |
| `formula name(a)` | Passos que dão um valor |
| `every 10 minutes`, `start` | Passos que rodam sozinhos. Veja [Tarefas automáticas](timers) |
| `route GET /path` | Um endereço da API do próprio app. Veja [API](api) |

### Escrita

- Recue com dois espaços. Não há tabulações nem comentários.
- A ordem dos blocos não importa.
- Uma coisa em cada linha. O que pertence a uma linha vai abaixo dela, com dois espaços a mais.
- Nomes usam letras minúsculas, números e `_`. `next_visit` aparece como "Next visit".
- Textos vão entre aspas, duplas ou simples: `"Oi"`, `'Oi'`. Use `\n` para uma nova linha, e `"""` em volta de um texto com várias linhas.
- Dentro de parênteses ou colchetes, uma linha longa pode quebrar depois de uma vírgula.
- Estes não podem ser nomes: `id in and or not empty yes no true false if then else this`.

### Ajustes do app

| Ajuste | O que faz |
|---|---|
| `currency: BRL` | Mostra o dinheiro nesta moeda |
| `connects: api.example.com` | Endereços com que o app pode falar. Veja [Serviços online](services) |
| `secrets: service_key` | Chaves que o rio pede à pessoa |
| `database: firebase` | Guarda os registros de `list` no Firebase. Veja [Banco de dados](database) |
| `firebase:` | Contas e dados na internet. Veja [Firebase](firebase) |
| `api: 8080` | Liga a [API](api) do próprio app |

# Dados

## data | Listas e campos | Listas no rio: registros e campos

Uma `list` guarda registros de um tipo. Escreva um campo em cada linha, e o rio faz os formulários para adicionar, editar e excluir.

@code

Dê o nome no singular. O primeiro campo é o título do registro.

### Tipos

Não há nada para declarar. O rio descobre o tipo pelo uso e pelo nome, em inglês:

| Tipo | Como o rio sabe |
|---|---|
| Texto curto | Qualquer outro campo |
| Texto longo | Termina em `text`, `description`, `details` ou `comments` |
| Número | É somado, multiplicado, dividido ou comparado com um número |
| Dinheiro | Um número chamado `price`, `value`, `amount`, `cost`, `salary`, `budget`, `fee` ou `balance`, com `currency` no app |
| Data | Termina em `date`, `birthday` ou `deadline`, ou é comparado com uma data. `date` sozinho começa com hoje |
| Escolha | Tem opções, entre aspas: `stage: "Lead" "Won"`. A primeira é a padrão |
| Caixa de marcar | As opções são `yes or no` |
| Telefone, email | Termina em `phone`, `mobile`, `whatsapp` ou `email` |
| Imagem, vídeo, som, arquivo | Termina em `photo`, `image`, `picture`, `logo`, `video`, `audio`, `file`, `attachment` ou `document` |
| Outro registro | Tem o nome de outra lista. Veja [Ligações](links) |

### Escolha o tipo você mesmo

Escreva depois do nome: `weight: number`.

Os tipos são `text`, `long_text`, `number`, `money`, `date`, `phone`, `email`, `password`, `image`, `video`, `audio` e `file`.

## links | Ligações entre registros | Ligações entre registros no rio

Um campo com o nome de outra lista aponta para um registro dela. No plural, é uma lista.

@code

| Escreva | O que é |
|---|---|
| `company` | Uma empresa, escolhida de uma lista no formulário |
| `people` | Todas as pessoas que apontam para esta empresa |
| `seller: one person` | Uma pessoa, em um campo com outro nome |
| `staff: many person` | Várias pessoas, em um campo com outro nome |

### Ler uma ligação

- A partir de uma pessoa, `company.name` é o nome da empresa.
- A partir de uma empresa, `count(people)` é quantas pessoas ela tem.

Uma lista também funciona sozinha, sem um campo apontando de volta. Ela é preenchida por dentro do próprio registro.

## calculations | Cálculos | Cálculos no rio: fórmulas, totais e filtros

Use `=` dentro de uma lista para cada registro, e `total` para todos eles.

@code

### Operadores

| Para | Escreva |
|---|---|
| Contas | `+ - * / %` e parênteses |
| Comparar | `is`, `is not`, `< > <= >=` |
| Combinar | `and`, `or`, `not` |
| Um entre vários | `stage in ("Lead", "Won")` |
| Escolher | `if late then "Atrasado" else "Em dia"` |
| Juntar textos | `"Oi " + name` |
| Datas | `today`, `now`, `today - 14 days`. Uma data menos outra dá dias |
| Nada | `empty`. `not phone` pergunta se está vazio |

As opções sempre vão entre aspas: `stage is "In progress"`.

### Somar vários registros

| Escreva | O que dá |
|---|---|
| `count(client)` | Quantos são |
| `sum(client.value)` | A soma de um campo |
| `average`, `min`, `max` | A média, o menor e o maior |
| `first(note.date)`, `last(note.date)` | A mais antiga e a mais nova |

Dentro de `list client`, `count(notes)` conta só as notas daquele cliente.

### Filtrar e ordenar

| Escreva | O que faz |
|---|---|
| `client where stage is "Won"` | Só alguns registros |
| `client sort name` | Em ordem. `sort value down` começa do maior |
| `client limit 10` | Só os primeiros |

Eles podem ir juntos: `client where open sort value down limit 5`.

### Valores vazios

- Em uma soma, contam como 0. Em uma multiplicação, o resultado fica vazio.
- Uma comparação com `<` ou `>` é falsa.

## functions | Funções | Todas as funções do rio

Todas as funções do rio, prontas para usar em qualquer cálculo ou ação.

### Números

| Função | O que dá |
|---|---|
| `round(x)`, `round(x, 2)` | Arredondado |
| `floor(x)`, `ceil(x)` | Arredondado para baixo, ou para cima |
| `abs(x)`, `sqrt(x)`, `power(x, y)` | Sem o sinal, raiz quadrada, potência |
| `min(a, b)`, `max(a, b)` | O menor, ou o maior |
| `random()`, `random(6)` | De 0 a 1, ou de 1 a 6 |
| `number("12,50")` | Um texto como número |
| `money(x)`, `format(x, 2)` | Um texto com a moeda, ou com 2 casas decimais |

### Textos

| Função | O que dá |
|---|---|
| `upper(x)`, `lower(x)`, `trim(x)` | Em maiúsculas, em minúsculas, sem espaços em volta |
| `length(x)` | Quantas letras |
| `contains(x, "a")`, `starts_with`, `ends_with` | `yes` ou `no` |
| `replace(x, "a", "b")` | Com `a` trocado por `b` |
| `slice(x, 0, 10)` | As 10 primeiras letras |
| `split(x, ",")`, `join(list, ", ")` | Um texto em lista, e de volta |
| `text(x)` | Qualquer coisa como texto |

### Datas

| Função | O que dá |
|---|---|
| `day(x)`, `month(x)`, `year(x)` | `month` é como `2027-01`, então `month(date) is month(today)` é este mês |
| `weekday(x)` | Como `monday` |
| `minutes_between(a, b)` | Os minutos de uma até a outra |
| `format(now, "DD/MM/YYYY HH:mm")` | Escrita do seu jeito |
| `date("2027-01-31")` | Um texto como data |

### Listas e valores com nome

| Escreva | O que dá |
|---|---|
| `[1, 2, 3]` | Uma lista. `list[0]` é o primeiro e `list[-1]` o último |
| `{name: "Ana", age: 30}` | Valores com nome, lidos com `x.name` |
| `length(x)`, `reverse(x)`, `unique(x)` | Quantos são, ao contrário, sem repetir |
| `append(list, x)`, `slice(list, 0, 3)` | Com mais um item, ou um pedaço |
| `range(5)`, `range(0, 10, 2)` | De 1 a 5, ou de 0 a 10 de 2 em 2 |
| `keys(x)`, `values(x)` | Os nomes, e os valores |
| `find(client, 12)` | O registro com este `id` |

### Formatos e segurança

| Função | O que faz |
|---|---|
| `json(x)`, `parse_json(x)` | Escreve e lê JSON |
| `csv(list)`, `parse_csv(x)` | Escreve e lê CSV |
| `url_encode(x)`, `base64(x)`, `from_base64(x)` | Códigos para endereços e serviços |
| `hash_password(x)`, `check_password(x, hash)` | Guarda e confere uma senha |
| `sha256(x)`, `hmac_sha256(key, x)`, `uuid()` | Assinaturas, e um código único |

# Telas

## screens | Telas e partes | Telas no rio: textos, layout e condições

Cada `screen`, dentro de `display`, é uma aba do app. O que você escreve nela aparece de cima para baixo.

@code

`screen "Detalhes" hidden` não tem aba. Abra com `go "Detalhes"`.

### Mostrar

| Parte | O que mostra |
|---|---|
| `title:`, `subtitle:`, `text:` | Um texto ou um cálculo |
| `number: "Abertas" count(task)` | Um valor em letras grandes |
| `image: "logo.png"`, `video:`, `audio:` | Um arquivo ao lado do `.rio`, um campo ou um endereço `https` |
| `markdown: value` | Um texto maior com títulos, listas, tabelas, **negrito** e links |
| `code: value` | Um texto exatamente como é |
| `link: "Site" to "https://..."` | Um link para um endereço ou para uma tela |
| `button: "Salvar" do save()` | Executa uma [ação](logic) |

Para registros, veja [Listas e gráficos](lists). Para digitar e escolher, veja [Formulários e campos](inputs).

### Organizar

| Parte | O que faz |
|---|---|
| `row`, `column` | Lado a lado, ou empilhado |
| `box` | Um cartão |
| `grid: 3` | Colunas |
| `divider`, `space` | Uma linha, ou um espaço vazio que empurra o resto para o fim |

O que vai dentro fica recuado abaixo.

### Repetir e esconder

| Parte | O que faz |
|---|---|
| `for each c in client` | Repete para cada registro |
| `if`, `else if`, `else` | Mostra só em alguns casos |

Qualquer parte pode ser clicável: `box do choose(c)`.

## lists | Listas e gráficos | Tabelas, quadros, calendários e gráficos no rio

Cada uma já tem o botão de adicionar, e abre o registro com um clique.

@code

### Tipos

| Parte | O que mostra |
|---|---|
| `table: client` | Linhas |
| `cards: note` | Cartões |
| `board: deal by stage` | Colunas para arrastar, uma para cada opção |
| `calendar: bill by due_date` | Um mês |
| `chart: sum(bill.amount) by category` | Uma barra para cada grupo. Pode ser `by month(date)` |

`where` filtra: `table: bill where not paid`.

### Linhas que vão dentro

| Linha | O que faz |
|---|---|
| `show: name phone` | Os campos que aparecem. O primeiro é o título |
| `sort: due_date` | Ordena. `sort: amount down` começa do maior |
| `search: name phone` | Um campo de busca. Para `table` e `cards` |
| `highlight: late` | Marca alguns registros. Para `table` e `cards` |
| `click: choose` | Executa uma ação em vez de abrir o registro |

`table` e `cards` também mostram a resposta de um serviço: `table: answer.items`.

## inputs | Formulários e campos | Formulários, campos e janelas no rio

`form` adiciona ou edita um registro. Os outros campos preenchem um valor [`temporary`](logic).

@code

| Parte | O que faz |
|---|---|
| `form: client` | Adiciona um registro. `form: chosen` edita um |
| `field: search "Buscar"` | Uma linha. O texto é a dica |
| `long field: draft "Mensagem"` | Várias linhas |
| `checkbox: only_open "Só abertas"` | `yes` ou `no` |
| `choice: city from ["Rio", "Lisboa"]` | Um item de uma lista. Ou dos registros: `from client` |
| `upload: document` | Um arquivo. `read_file(document)` dá o texto dele |
| `popup: adding "Novo"` | Uma janela sobre a tela, aberta enquanto o valor é `yes` |

### Fazer algo quando muda

Adicione `do`: `field: question do ask()` executa com Enter. Os outros executam quando mudam.

## styling | Aparência | Aparência no rio: design e qualquer CSS

Todo app já nasce bonito, no claro e no escuro. Para mudar algo, escreva em `design`. As telas só dizem o que existe.

@code

| Em `design` | O que muda |
|---|---|
| `app` | As cores e as letras do app inteiro. Veja [Temas](themes) |
| O nome de uma parte, como `button` ou `title` | Todas as partes desse tipo |
| Um nome seu, como `card` | Só as partes que pedem por ele, com `as` |

| Na tela | O que faz |
|---|---|
| `box as card` | Fica como `card` |
| `box as card big` | Usa os dois |
| `box as card if chosen` | Só em alguns casos. Pode ter um `else`: `as card if chosen else plain` |

Quando há um `do`, ele vem por último: `box as card do choose(c)`.

### Ajustes

**Qualquer propriedade CSS funciona**, com `_` no lugar de `-`: `z_index`, `grid_column`, `aspect_ratio`.

| Nome curto | O que é |
|---|---|
| `size`, `weight`, `bold`, `italic` | As letras |
| `align`, `justify`, `direction`, `wrap`, `grow` | A posição |
| `columns`, `rows`, `gap` | A grade |
| `space_inside`, `space_outside` | O espaço em volta do que está na parte, e em volta da parte |
| `round`, `shadow`, `scroll` | Cantos redondos, sombra, rolagem |

### Valores

- Números são pixels: `space_inside: 10 20`. Outras unidades também funcionam: `width: 50%`.
- Com parênteses ou vírgulas, use aspas: `"linear-gradient(120deg, #5b4bdb, #ff8a5c)"`.
- Valores podem ser calculados: `color: if late then danger else ink`.
- Estas cores acompanham o claro e o escuro: `accent`, `panel`, `page`, `ink`, `muted`, `line`, `danger`, `highlight`.

### Só às vezes

Dentro de um nome, estes têm os ajustes que só valem às vezes:

| Escreva | Quando |
|---|---|
| `hover`, `focus`, `active` | Com o mouse em cima, escolhido, apertado |
| `dark` | No visual escuro |
| `phone` | Em janelas estreitas |
| `if`, `else` | Quando algo é verdadeiro |

### Com valores

Um nome pode receber valores, para ficar diferente em cada lugar:

@code

## themes | Temas | Temas no rio: cores, fontes e abas de um app

O `app` dentro de `design` muda o app inteiro. Uma cor basta: o rio faz as outras combinarem.

@code

| Ajuste | O que muda |
|---|---|
| `accent`, `background`, `panel` | As cores principais |
| `text`, `muted`, `line` | Letras, letras suaves e linhas |
| `danger`, `highlight` | Problemas e registros marcados |
| `button`, `button_text` | O botão principal |
| `font`, `size` | As letras |
| `round` | Cantos redondos |
| `width` | A largura máxima do conteúdo |
| `mode` | `light` ou `dark`, para permitir só um |
| `tabs` | `top`, `side` ou `hidden` |

Uma fonte pode ser um arquivo ao lado do `.rio`: `font: "Inter.woff2"`.

# Lógica

## logic | Ações e fórmulas | Lógica no rio: ações, fórmulas e valores temporários

Um `temporary` lembra, uma `formula` calcula e uma `action` muda as coisas.

@code

Um `temporary` não é salvo: ele recomeça quando o app abre.

### Mudar

| Passo | O que faz |
|---|---|
| `message = "Oi"` | Muda um valor temporário, ou dá nome a um novo. `+= -= *= /=` também funcionam |
| `item.stock = 5` | Muda um campo de um registro |
| `add sale(quantity: 2)` | Cria um registro |
| `delete item` | Exclui um registro, ou todos de uma lista |

### Decidir e repetir

| Passo | O que faz |
|---|---|
| `if`, `else if`, `else` | Só em alguns casos |
| `for each item in list` | Para cada item |
| `while x > 0` | Enquanto for verdadeiro |
| `break`, `continue` | Sai da repetição, ou vai para a próxima volta |
| `result value` | Termina, e dá o valor |

### Avisar a pessoa

| Passo | O que faz |
|---|---|
| `show "Salvo"` | Uma mensagem curta |
| `stop "Preencha o nome."` | Para, com um problema |
| `go "Clientes"` | Abre uma tela |
| `open client`, `open new client(name: "Ana")` | Abre o formulário de um registro, ou de um novo |
| `copy(text)` | Copia um texto |
| `save_file("lista.csv", text)` | Salva um arquivo |

### Quando algo dá errado

| Passo | O que faz |
|---|---|
| `try` e `otherwise problem` | Executa outros passos se os primeiros falharem. `problem` é a mensagem |
| `log value` | Escreve uma nota abaixo do código |
| `wait(2)` | Espera 2 segundos |

## timers | Tarefas automáticas | Tarefas automáticas no rio: passos que rodam sozinhos

`every` roda de tempos em tempos, e `start` uma vez, quando o app abre.

@code

As unidades são `seconds`, `minutes`, `hours` e `days`. Só rodam enquanto o app está aberto.

# Pessoas e internet

## accounts | Login e permissões | Login, telas privadas e permissões no rio

Para um app que várias pessoas usam no mesmo computador. `me()` é quem entrou.

@code

| Escreva | O que faz |
|---|---|
| `sign_in(person)`, `sign_out()` | Muda quem é `me()` |
| `password: password` | Uma senha, guardada embaralhada e nunca mostrada |
| `check_password(typed, person.password)` | Se está certa |
| `screen "Members" when ...` | A tela só existe para algumas pessoas |
| `action clean() when ...` | A ação só funciona para algumas pessoas |
| `allow see, add, change, delete: ...` | Quem pode fazer cada coisa com os registros |

O que não tem `allow` é permitido a todos.

**Isto não é uma tranca contra o dono do computador,** que pode mudar o arquivo `.rio`. Para pessoas em computadores diferentes, use [Firebase](firebase).

Um exemplo completo: [`team.rio`](examples/team.rio).

## database | Banco de dados | O banco de dados de um app rio: local ou Firebase

Os registros moram em um banco criptografado no computador. Uma linha abaixo de `app` guarda tudo no Firebase, e o resto do código continua igual.

@code

### O que muda

- O rio mostra uma tela de entrada pronta, com email e senha.
- Cada conta vê os seus próprios registros, em qualquer computador.
- O app precisa de internet, e pode ser [exportado para a web](export).
- O rio pergunta antes de enviar os registros que estavam neste computador. Eles também continuam nele.

Para dividir os mesmos registros, use a mesma conta. Para registros de pessoas diferentes, use [`cloud_list`](firebase).

### Configurar uma vez

1. Crie um projeto em console.firebase.google.com e adicione um app da web.
2. Copie o `projectId` e a `apiKey` para a linha. A chave é pública.
3. Em Authentication, ative Email/Password.
4. Crie um banco Firestore, e ponha isto nas Rules dele:

@code

Essas regras deixam cada pessoa alcançar só o que é dela. Regras novas podem levar alguns minutos para valer. Use um projeto para cada app. Arquivos podem ter até 10 MB.

## firebase | Firebase | Conectar um app rio ao Firebase

Contas e dados na internet, divididos entre pessoas e computadores.

@code

### Contas

| Escreva | O que faz |
|---|---|
| `sign_up(email, password)` | Cria uma conta e entra |
| `sign_in(email, password)`, `sign_out()` | A pessoa continua conectada na próxima vez |
| `reset_password(email)` | Manda um email para escolher outra senha |
| `me()` | Tem `id`, `email` e `role` |

### Dados

| Escreva | O que faz |
|---|---|
| `cloud_list("tasks", filter: {done: no}, sort: "title", limit: 50)` | As linhas. Só o nome é obrigatório |
| `cloud_get("tasks", id)` | Uma linha |
| `cloud_add("tasks", {title: "Oi"})` | Cria |
| `cloud_change("tasks", id, {done: yes})` | Muda |
| `cloud_delete("tasks", id)` | Exclui |

Nada chega sozinho. Carregue de novo depois de uma mudança, ou com [`every`](timers).

### Configurar o Firebase

1. Crie um projeto em console.firebase.google.com e adicione um app da web.
2. Copie o `projectId` e a `apiKey`.
3. Em Authentication, ative Email/Password.
4. Crie um banco Firestore, e ponha isto nas Rules dele:

@code

No Firebase, o `filter: {owner: me().id}` é obrigatório.

### A chave está segura no código?

Sim, essa chave é pública. **Quem protege os dados são as regras do serviço,** então escreva as regras antes de alguém usar o app. O rio recusa chaves secretas.

### Papéis

`me().role` vem de uma custom claim no Firebase. Use também nas regras, não só em `when`.

Exemplo completo: [`firebase.rio`](examples/firebase.rio).

## services | Serviços online | Usar APIs no rio: pedidos, chaves e Claude

Busque e envie informações na internet. Liste os endereços em `connects`, e a pessoa permite na primeira vez.

@code

### Pedidos

| Escreva | O que faz |
|---|---|
| `get(address)` | Lê |
| `post`, `put`, `patch`, `remove` | Enviam, mudam e excluem |

| Opção | O que é |
|---|---|
| `query: {…}` | O que vai depois do `?` no endereço |
| `headers: {…}` | Cabeçalhos |
| `body: {…}` | O que é enviado, como JSON |
| `form: {…}` | O que é enviado, como formulário |
| `timeout: 120` | Quantos segundos esperar. Sem ele, 60 |
| `full: yes` | Dá `{status, headers, body}`, e não para em um problema |

O JSON já vem lido: `answer.items[0].name`. Se o serviço recusar, a ação para e mostra por quê.

### Chaves

Nunca escreva uma chave no código. Dê um nome a ela em `secrets`: o rio pede à pessoa e guarda com criptografia.

@code

### Endereços

- Só `https` funciona, menos para `localhost`.
- `*.example.com` permite todo endereço que termina assim.
- A porta precisa ser escrita: `localhost:3000`.

## api | Sua própria API | Fazer uma API com rio: rotas, chaves e webhooks

Outros programas podem ler e mudar os dados do app enquanto ele está aberto.

@code

### Rotas

| Escreva | O que é |
|---|---|
| `route GET /products` | Também `POST`, `PUT`, `PATCH` e `DELETE` |
| `/products/:id` | `id` é o que veio neste lugar, como texto |
| `request.body`, `request.query`, `request.headers` | O que foi enviado. Também `method`, `path`, `text` e `ip` |
| `result value` | Responde com JSON |
| `reply(404, value)` | Responde com outro status |
| `stop "Envie um nome."` | Responde 400 com a mensagem |

### Quem pode usar

- Cada pedido precisa da chave do app: `Authorization: Bearer KEY`. Ela fica em **Arquivo**, **Chave da API**.
- `route GET /status public` funciona sem a chave. Em webhooks, confira a assinatura, como em [`whatsapp.rio`](examples/whatsapp.rio).
- Só este computador acessa. `api: 8080 open to network` abre para a rede local.
- Os limites são 20 MB por pedido, e 600 pedidos por minuto.

# Compartilhar

## export | Exportar um app | Exportar um app rio para Windows, Linux ou web

No rio, vá em **Arquivo**, **Exportar o app**, e escolha um ícone. Quem recebe não precisa do rio.

| Para | O que você recebe |
|---|---|
| Windows | Um `.exe` |
| Linux | Um `.AppImage`. Se não abrir, permita executar nas propriedades dele |
| Web | Um `index.html`, ou um `.zip` com uma página para cada tela |

Seus dados, senhas e chaves nunca vão junto.

### Colocar na web

Envie os arquivos para a Vercel, a Netlify, o GitHub Pages ou outra hospedagem. Não há servidor para manter.

Cada tela tem endereço próprio, como `/plans/`, e os buscadores encontram todas.

### O que não funciona na web

| Não funciona | Por quê, e o que usar |
|---|---|
| `list` | Mora em um computador. Adicione [`database: firebase`](database) |
| `secrets` | Qualquer pessoa poderia ler na página |
| `api`, `route` | Não há um programa rodando para responder |

Exemplos: [`cafe.rio`](examples/cafe.rio), e [`launch.rio`](examples/launch.rio) com uma lista de espera.
