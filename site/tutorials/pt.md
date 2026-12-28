# create-an-app-with-ai | Como criar um app com IA sem saber programar
Peça um app ao Claude, ao ChatGPT ou a outra IA e receba um arquivo só, que abre com dois cliques. Do pedido ao app funcionando, passo a passo.

Você pede um app simples a uma IA e recebe pastas, comandos e um servidor para configurar. Com o rio, a resposta é **um arquivo**. Neste tutorial, você vai criar um app para cuidar das plantas da casa. Este é o resultado:

@demo

## 1. Instale o rio

[Baixe o rio](download) para Windows ou Linux e clique em **Instalar**. É grátis e não pede cadastro. Se preferir só experimentar, use o [playground](playground), que roda no navegador.

## 2. Faça o pedido à IA

Copie isto e cole no Claude, no ChatGPT, no Gemini ou em outra IA. O link ensina a linguagem inteira a ela.

```
https://riolang.org/llms-full.txt

Faça um app em rio para cuidar das minhas plantas. Quero anotar o nome,
o lugar da casa, de quantos em quantos dias rego e a última rega.
Mostre quais estão com sede hoje, com um botão para marcar que reguei.
```

Se a IA disser que não consegue abrir links, abra o endereço, copie o texto da página e cole junto com o pedido.

Um bom pedido diz três coisas:

- **O que guardar:** nome, lugar, última rega.
- **O que calcular:** quais estão com sede.
- **O que aparecer na tela:** a lista de hoje, com um botão.

## 3. Abra o app

A resposta deve ser parecida com esta:

```text
app "Minhas Plantas"

data planta
  nome, lugar
  a_cada_dias: number
  última_rega: date
  com_sede = not última_rega or today - última_rega >= a_cada_dias

total com_sede = count(planta where com_sede)

action regar(p)
  p.última_rega = today
  show p.nome + " está feliz!"

screen "Hoje"
  number: com_sede
  for p in planta where com_sede sort nome
    row
      text: p.nome + ", " + p.lugar
      space
      button: "Reguei" do regar(p)
  if com_sede == 0
    text: "Ninguém com sede hoje."

screen "Plantas"
  table: planta(nome, lugar, a_cada_dias, última_rega)
  sort: nome
```

No rio, clique em **Novo projeto**, cole o código e clique em **Salvar**. O app aparece na hora. Outra forma é salvar o texto como `plantas.rio` e dar dois cliques no arquivo.

## 4. Peça mudanças

Mande o código de volta para a IA e diga o que mudar, uma coisa por vez: "adicione uma foto para cada planta" ou "mostre um calendário das regas". Troque o código no rio e salve. Os dados que você já cadastrou continuam lá.

## 5. Se aparecer um erro

O rio mostra a linha, o motivo e um exemplo certo. Clique em **Copiar a mensagem**, cole na conversa com a IA e peça para corrigir. Costuma bastar uma vez.

```sample
planta = nome | lugar | a_cada_dias | última_rega
planta: Samambaia | Varanda | 2 | @-3
planta: Jiboia | Sala | 5 | @-5
planta: Suculenta | Escritório | 15 | @-4
planta: Manjericão | Cozinha | 1 | @-1
planta: Orquídea | Quarto | 7 | @-2
```

# simple-crm | Como fazer um controle de clientes simples e grátis
Um CRM só seu, com funil de vendas para arrastar, previsão de quanto vai entrar e aviso de quem ficou esquecido. Funciona sem internet e sem mensalidade.

Planilha de clientes começa bem e vira bagunça. Um CRM de empresa tem coisa demais. Neste tutorial, você monta um **controle de clientes do seu tamanho**, em um arquivo, com os dados no seu computador. Mexa nele aqui mesmo:

@demo

## 1. Comece pelos clientes

`data` é o que o app guarda. Liste os campos separados por vírgula. O formulário para cadastrar, editar e excluir vem pronto.

```text
app "Meus Clientes"
  currency: BRL

data cliente
  nome, telefone, email, valor
  etapa: Contato, Proposta, Fechado, Perdido

screen "Clientes"
  table: cliente(nome, telefone, valor, etapa)
  search: nome, telefone
```

Repare que você não disse que `valor` é dinheiro nem que `telefone` é telefone. O rio entende pelo nome. E `etapa`, com opções depois dos dois-pontos, vira uma lista de escolha.

## 2. Mostre o funil

Uma linha transforma as etapas em colunas. Arrastar um cartão muda a etapa do cliente:

```text
screen "Funil"
  board: cliente(nome, valor) by etapa
```

## 3. Calcule quanto pode entrar

Um cliente está aberto enquanto não fechou nem se perdeu. Com isso, dá para somar só o que ainda está em jogo:

```text
data cliente
  nome, telefone, email, valor
  etapa: Contato, Proposta, Fechado, Perdido
  aberto = etapa in (Contato, Proposta)

total previsto = sum(cliente.valor where aberto)
```

## 4. Descubra quem você esqueceu

Guarde cada conversa com a data. Se o cliente está aberto e a última conversa tem mais de 14 dias, ele fica marcado na lista. O app completo:

```text
app "Meus Clientes"
  currency: BRL

data cliente
  nome, telefone, email, valor
  etapa: Contato, Proposta, Fechado, Perdido
  conversas: many conversa
  aberto = etapa in (Contato, Proposta)
  esquecido = aberto and last(conversas.dia) < today - 14 days

data conversa
  resumo
  dia: date

total previsto = sum(cliente.valor where aberto)
total fechado = sum(cliente.valor where etapa == Fechado)
total esquecidos = count(cliente where esquecido)

screen "Funil"
  number: previsto
  number: fechado
  number: esquecidos
  board: cliente(nome, valor) by etapa

screen "Clientes"
  table: cliente(nome, telefone, valor, etapa)
  search: nome, telefone
  sort: nome
  highlight: esquecido
```

Para anotar uma conversa, clique no cliente e adicione em **Conversas**.

## Mude para o seu negócio

Troque os nomes das etapas pelas suas, como `Orçamento, Aprovado, Em produção, Entregue`. Adicione os campos que faltam, como `cidade` ou `aniversário: date`. Se quiser abrir a mesma lista no trabalho e em casa, veja como [colocar os dados online](tutorials/put-data-online).

```sample
cliente = nome | telefone | email | valor | etapa
conversa = resumo | dia
cliente: Padaria Sol | (11) 5555-0110 | contato@padaria.example | 1200 | Proposta
  conversa: Enviei a proposta | @-3
cliente: Clínica Norte | (11) 5555-0144 | ana@clinica.example | 4800 | Contato
  conversa: Primeira reunião | @-20
cliente: Academia Pinheiro | (11) 5555-0127 | bruno@academia.example | 2100 | Contato
  conversa: Pediu referências | @-1
cliente: Hotel do Porto | (11) 5555-0190 | clara@hotel.example | 9500 | Fechado
  conversa: Assinou o contrato | @-6
cliente: Estúdio Lume | (11) 5555-0162 | diego@lume.example | 1600 | Perdido
```

# expense-tracker | Como fazer um app de controle de gastos
Anote o que entra e o que sai, veja para onde vai o dinheiro em um gráfico e acompanhe mês a mês, sem ligar a sua conta do banco a ninguém.

App de finanças costuma mostrar anúncio, cobrar assinatura ou pedir para conectar a conta do banco. O seu não precisa de nada disso. Aqui você faz um **controle de gastos que fica só no seu computador**, criptografado:

@demo

## 1. O que guardar

Cada linha do extrato vira um `lançamento`:

```text
data lançamento
  descrição, valor
  dia: date
  tipo: Gasto, Entrada
  categoria: Comida, Casa, Transporte, Saúde, Lazer, Trabalho, Outros
```

A primeira opção é a que já vem escolhida. Como quase tudo é gasto, `Gasto` vem antes.

## 2. O que vale para este mês

`month(dia)` dá o mês de uma data. Comparando com o mês de hoje, o app sabe o que mostrar, e vira o mês sozinho:

```text
  deste_mês = month(dia) == month(today)
```

## 3. Somas e gráficos

`sum` soma, `where` filtra e `chart` desenha. Este é o app completo:

```text
app "Meus Gastos"
  currency: BRL

data lançamento
  descrição, valor
  dia: date
  tipo: Gasto, Entrada
  categoria: Comida, Casa, Transporte, Saúde, Lazer, Trabalho, Outros
  deste_mês = month(dia) == month(today)

total entrou = sum(lançamento.valor where tipo == Entrada and deste_mês)
total saiu = sum(lançamento.valor where tipo == Gasto and deste_mês)
total sobrou = entrou - saiu

screen "Este mês"
  number: entrou
  number: saiu
  number: sobrou
  chart: sum(lançamento.valor where tipo == Gasto and deste_mês) by categoria
  table: lançamento(descrição, valor, categoria, dia) where deste_mês
  sort: dia down

screen "Todos os meses"
  chart: sum(lançamento.valor where tipo == Gasto) by month(dia)
  table: lançamento(descrição, valor, tipo, categoria, dia)
  search: descrição
  sort: dia down
```

## 4. Coloque um limite

Quer um aviso quando passar da conta? Troque a tela por esta:

```text
screen "Este mês"
  number: saiu
  if saiu > 3000
    text: "Passou de R$ 3.000 este mês." with color: danger, weight: 600
```

## Para usar de verdade

- **Anote na hora.** Uma compra leva poucos segundos: descrição, valor e categoria.
- **Tenha poucas categorias.** Com sete, o gráfico conta uma história. Com trinta, não.
- **Guarde uma cópia.** Em **Arquivo**, **Salvar uma cópia dos dados**, o rio cria um arquivo protegido por senha.

```sample
lançamento = descrição | valor | dia | tipo | categoria
lançamento: Salário | 4200 | @0 | Entrada | Trabalho
lançamento: Aluguel | 1450 | @0 | Gasto | Casa
lançamento: Mercado | 386.4 | @0 | Gasto | Comida
lançamento: Ônibus | 120 | @0 | Gasto | Transporte
lançamento: Cinema | 64 | @0 | Gasto | Lazer
lançamento: Farmácia | 58.9 | @0 | Gasto | Saúde
lançamento: Padaria | 32.5 | @0 | Gasto | Comida
lançamento: Salário | 4200 | @-31 | Entrada | Trabalho
lançamento: Aluguel | 1450 | @-31 | Gasto | Casa
lançamento: Mercado | 612 | @-33 | Gasto | Comida
lançamento: Show | 180 | @-35 | Gasto | Lazer
lançamento: Aluguel | 1450 | @-62 | Gasto | Casa
lançamento: Mercado | 540 | @-64 | Gasto | Comida
lançamento: Dentista | 250 | @-66 | Gasto | Saúde
```

# inventory-control | Como fazer um controle de estoque simples
Produtos, quantidade mínima, aviso do que precisa comprar e botões para dar entrada e saída. Um controle de estoque para loja pequena, em um arquivo.

Descobrir que acabou só quando o cliente pede é caro. Neste tutorial, você faz um **controle de estoque com aviso de reposição** e botões para registrar o que entra e o que sai:

@demo

## 1. Cadastre os produtos

Cada produto tem a quantidade que existe e a mínima que você quer ter. A comparação entre as duas diz o que está acabando:

```text
data produto
  nome, fornecedor
  quantidade: number
  mínimo: number
  custo: money
  preço: money
  acabando = quantidade <= mínimo
```

`acabando` nunca precisa ser preenchido. Ele se atualiza sozinho quando a quantidade muda.

## 2. Registre entradas e saídas

Uma `action` são passos que mudam algo. Esta tira do estoque, mas antes confere se tem o suficiente:

```text
action saída(p)
  if p.quantidade < 1
    stop "Não tem mais " + p.nome + "."
  p.quantidade -= 1
```

`stop` interrompe e mostra o aviso. Assim o estoque nunca fica negativo.

## 3. Junte tudo

```text
app "Estoque"
  currency: BRL

data produto
  nome, fornecedor
  quantidade: number
  mínimo: number
  custo: money
  preço: money
  acabando = quantidade <= mínimo
  parado = quantidade * custo

total produtos = count(produto)
total para_comprar = count(produto where acabando)
total dinheiro_em_estoque = sum(produto.parado)

action entrada(p)
  p.quantidade += 1

action saída(p)
  if p.quantidade < 1
    stop "Não tem mais " + p.nome + "."
  p.quantidade -= 1

screen "Balcão"
  number: produtos
  number: para_comprar
  number: dinheiro_em_estoque
  for p in produto sort nome
    row
      text: p.nome with weight: 600
      if p.acabando
        text: "acabando" with color: danger
      space
      text: p.quantidade
      button: "Saiu 1" do saída(p)
      button: "Entrou 1" do entrada(p)

screen "Comprar"
  table: produto(nome, fornecedor, quantidade, mínimo) where acabando
  sort: fornecedor

screen "Produtos"
  table: produto(nome, quantidade, mínimo, custo, preço, fornecedor)
  search: nome, fornecedor
  sort: nome
  highlight: acabando
```

## 4. Leve a lista ao fornecedor

Um botão pode copiar a lista de compras para colar no WhatsApp:

```text
action copiar_lista()
  lista = "Preciso de:"
  for p in produto where acabando
    lista += "\n- " + p.nome
  copy(lista)
  show "Lista copiada"

screen "Comprar"
  button: "Copiar a lista" do copiar_lista()
  table: produto(nome, fornecedor, quantidade, mínimo) where acabando
```

## Ideias para continuar

Adicione uma foto a cada produto com o campo `foto`, ou `validade: date` para ver o que vence primeiro. Para usar em mais de um computador, veja como [colocar os dados online](tutorials/put-data-online).

```sample
produto = nome | fornecedor | quantidade | mínimo | custo | preço
produto: Café em grãos 1 kg | Fazenda Alta | 14 | 6 | 42 | 69
produto: Caneca branca | Cerâmica Lua | 3 | 8 | 12 | 29
produto: Filtro de papel | Casa do Café | 40 | 15 | 4 | 9.9
produto: Moedor manual | Casa do Café | 2 | 2 | 85 | 159
produto: Prensa francesa | Casa do Café | 7 | 3 | 60 | 119
```

# appointment-book | Como fazer uma agenda de atendimentos
Horários do dia, calendário do mês e quanto já entrou, para salão, clínica ou quem atende por conta própria. Com botão para confirmar e para concluir.

Caderno não avisa quem falta confirmar e não soma o mês. Aqui você faz uma **agenda de atendimentos** com o dia em uma tela e o mês em outra:

@demo

## 1. O que é um horário

```text
data horário
  cliente, telefone
  dia: date
  hora
  serviço: Corte, Cor, Unhas, Massagem
  situação: Marcado, Confirmado, Feito, Faltou
  preço: money
```

`serviço` e `situação` são listas de escolha. Troque pelas suas: `Consulta, Retorno`, `Banho, Tosa` ou o que você oferecer.

## 2. O dia em uma tela

A tela de hoje mostra só o que é de hoje, na ordem da hora, com um botão que muda conforme a situação:

```text
  for h in horário where dia == today sort hora
    row
      text: h.hora + " " + h.cliente
      space
      if h.situação == Marcado
        button: "Confirmar" do h.situação = Confirmado
      else if h.situação == Confirmado
        button: "Concluir" do h.situação = Feito
```

## 3. A agenda completa

```text
app "Agenda"
  currency: BRL

data horário
  cliente, telefone
  dia: date
  hora
  serviço: Corte, Cor, Unhas, Massagem
  situação: Marcado, Confirmado, Feito, Faltou
  preço: money
  de_hoje = dia == today

total hoje = count(horário where de_hoje)
total falta_confirmar = count(horário where de_hoje and situação == Marcado)
total entrou_no_mês = sum(horário.preço where situação == Feito and month(dia) == month(today))

screen "Hoje"
  number: hoje
  number: falta_confirmar
  number: entrou_no_mês
  for h in horário where de_hoje sort hora
    row
      text: h.hora with weight: 700
      text: h.cliente + ", " + h.serviço
      space
      text: h.situação with color: muted
      if h.situação == Marcado
        button: "Confirmar" do h.situação = Confirmado
      else if h.situação == Confirmado
        button: "Concluir" do h.situação = Feito
  button: "Novo horário" do open new horário(dia: today)

screen "Calendário"
  calendar: horário(hora, cliente) by dia
  sort: hora

screen "Todos"
  table: horário(cliente, dia, hora, serviço, preço, situação)
  search: cliente, telefone
  sort: dia down
```

Escreva a hora sempre com quatro números, como `09:30`, para a ordem ficar certa.

## 4. Copie o lembrete

Este botão deixa a mensagem pronta para colar na conversa com o cliente:

```text
action lembrar(h)
  copy("Oi, " + h.cliente + "! Seu horário é hoje às " + h.hora + ". Posso confirmar?")
  show "Mensagem copiada"
```

Coloque `button: "Lembrar" do lembrar(h)` ao lado do botão de confirmar.

```sample
horário = cliente | telefone | dia | hora | serviço | situação | preço
horário: Ana Costa | (11) 5555-0110 | @0 | 09:00 | Corte | Feito | 80
horário: Bruno Dias | (11) 5555-0121 | @0 | 10:30 | Corte | Confirmado | 60
horário: Clara Nunes | (11) 5555-0133 | @0 | 14:00 | Cor | Marcado | 190
horário: Diego Alves | (11) 5555-0148 | @0 | 16:15 | Massagem | Marcado | 120
horário: Elisa Prado | (11) 5555-0151 | @1 | 11:00 | Unhas | Marcado | 45
horário: Fábio Lima | (11) 5555-0172 | @3 | 09:30 | Corte | Confirmado | 60
horário: Gabi Rocha | (11) 5555-0186 | @-2 | 15:00 | Cor | Faltou | 190
```

# put-data-online | Como colocar os dados do seu app online com Firebase
Veja os mesmos dados no trabalho, em casa e no navegador. É uma linha no código e uma configuração feita uma vez, com cada clique explicado.

Os dados de um app rio ficam no seu computador. Se você quer abri-los em **mais de um lugar**, uma linha manda tudo para o Firebase, o banco de dados do Google. O resto do código não muda. O app deste tutorial é este, e pode ser o seu:

@demo

## 1. Crie o projeto

1. Entre em [console.firebase.google.com](https://console.firebase.google.com) com a sua conta do Google e crie um projeto. O Google Analytics não é necessário.
2. Na página do projeto, adicione um app da **Web**, com o ícone `</>`, e dê um nome qualquer.
3. Vai aparecer um código com vários valores. Guarde só dois: o `projectId` e a `apiKey`.

## 2. Ligue as contas

1. No menu, abra **Authentication** e comece.
2. Escolha **E-mail/senha**, ative a primeira opção e salve.

## 3. Crie o banco

1. No menu, abra **Firestore Database** e crie um banco de dados. Não é o Realtime Database, que tem nome parecido.
2. Escolha um local perto de você. Ele não pode ser trocado depois.
3. Comece em **modo de produção**.

## 4. Cole as regras

As regras decidem quem vê o quê. Na aba **Regras** do Firestore, apague o que houver, cole isto e publique:

@rules

Elas dizem que cada pessoa só alcança o que é dela. Não pule este passo: a chave do app é pública, e são as regras que protegem os dados.

## 5. Escreva a linha

Coloque `database` logo abaixo do nome do app, com os seus dois valores:

```text
app "Minhas Tarefas"
  database: firebase "id-do-projeto", "chave"

data tarefa
  título
  prazo: date
  feita: no, yes
  atrasada = not feita and prazo < today

total abertas = count(tarefa where not feita)

screen "Tarefas"
  number: abertas
  table: tarefa(título, prazo, feita)
  sort: prazo
  highlight: atrasada
```

Salve. O app pede permissão para usar a internet e mostra uma tela de entrada, que o rio já traz pronta. Crie a sua conta e use. Em outro computador, abra o mesmo arquivo e entre com o mesmo email.

Se o app já tinha dados, o rio pergunta se você quer enviá-los. Eles também continuam no computador.

## Se algo não funcionar

| O que aparece | O que fazer |
|---|---|
| "As regras do serviço não deixam" | Confira o passo 4. Regras novas podem levar alguns minutos para valer: espere e clique em **Tentar de novo** |
| "Ative as contas com email e senha" | Volte ao passo 2 |
| "O serviço não conhece a chave" | Copie a `apiKey` de novo, sem espaços |

## Bom saber

- O app passa a precisar de internet.
- O que muda em um computador aparece no outro em cerca de meio minuto.
- Cada conta vê só os próprios dados. Para uma equipe ver a mesma lista, use a mesma conta, ou veja [dados compartilhados](docs/firebase).
- O Firebase tem um plano grátis com limites de uso por dia. Confira os valores no site dele.

```sample
tarefa = título | prazo | feita
tarefa: Enviar o orçamento | @1 | no
tarefa: Ligar para a gráfica | @-2 | no
tarefa: Renovar o domínio | @6 | no
tarefa: Pagar o fornecedor | @0 | yes
tarefa: Marcar o dentista | @9 | no
```

# publish-a-website | Como criar um site de uma página e publicar de graça
Uma página para o seu negócio, com serviços, preços e botão do WhatsApp, feita em um arquivo. Depois, coloque no ar sem pagar hospedagem.

Para mostrar o que você faz, uma página bem feita basta. Neste tutorial, você cria **um site com serviços e contato** e publica de graça. Esta é a página, funcionando:

@demo

## 1. Escreva a página

Em um site não há `data`, só telas. Este é o arquivo inteiro. Troque os textos e o telefone pelos seus:

```text
app "Jardim da Lia"
  language: pt
  about: "Jardinagem e paisagismo para casas e varandas, com visita grátis."

theme
  accent: #2f7d4f
  font: "Georgia, serif"
  radius: 14
  tabs: hidden

style capa
  background: "linear-gradient(135deg, #1f5a38, #58a86f)"
  color: white
  padding: 64 40
  radius: 22
  phone_padding: 36 22

style botão
  background: white
  color: #1f5a38
  padding: 12 22
  radius: 10
  weight: 700
  text_decoration: none

screen "Início" with max_width: 980, margin: 0 auto, gap: 28
  box as capa
    text: "Um jardim que cabe na sua casa." with size: 42, weight: 700, line_height: 1.1, phone_size: 30
    text: "Projeto, plantio e cuidado, da varanda ao quintal." with size: 18
    row with margin_top: 12
      link: "Chamar no WhatsApp" to "https://wa.me/5511955550110" as botão
  grid with columns: "repeat(auto-fit, minmax(230px, 1fr))", gap: 16
    for s in [{nome: "Projeto", texto: "Desenho do jardim com plantas para a sua luz.", preço: "a partir de R$ 350"}, {nome: "Plantio", texto: "Terra, vasos e mudas, tudo no lugar.", preço: "a partir de R$ 600"}, {nome: "Cuidado mensal", texto: "Poda, adubo e uma visita por mês.", preço: "R$ 180 por mês"}]
      box with padding: 22
        subtitle: s.nome
        text: s.texto
        text: s.preço with weight: 700, color: accent
  subtitle: "Perguntas"
  text: "Vocês atendem apartamento? Sim, varanda pequena é a nossa parte favorita."
  text: "A visita é paga? Não, a primeira é grátis."
```

O `about` é o texto que os buscadores mostram embaixo do nome. No link do WhatsApp, use o código do país e o DDD, só com números.

## 2. Veja no celular

Estreite a janela do rio. O que começa com `phone_`, como `phone_size: 30`, só vale em telas pequenas. A grade de serviços se ajeita sozinha.

## 3. Exporte para a web

No rio, abra **Arquivo**, **Exportar o app** e escolha **Web**. No [playground](playground), o botão é **Exportar para a web**. Você recebe um `index.html`. Se o site tiver mais de uma tela, é um `.zip`: extraia antes de publicar.

## 4. Coloque no ar

O caminho mais curto é o Netlify Drop:

1. Coloque o `index.html` em uma pasta vazia.
2. Abra [app.netlify.com/drop](https://app.netlify.com/drop) e arraste a pasta para a página.
3. O site ganha um endereço. Crie a conta grátis para ele não sair do ar e para trocar o nome.

Vercel, GitHub Pages e outras hospedagens também servem, porque é um site comum, sem servidor.

## 5. Apareça no Google

- Escreva no `about` o que você faz e para quem, com as palavras que as pessoas usam.
- Quando tiver um domínio, coloque `site: "https://seudominio.com"` abaixo de `app` e exporte de novo.
- Cadastre o site no [Google Search Console](https://search.google.com/search-console) e peça a indexação.

Quer mais ideias de visual? Veja os [exemplos](examples) de páginas prontas.

# turn-an-app-into-a-program | Como transformar seu app em um programa para enviar a alguém
Gere um .exe para Windows ou um .AppImage para Linux que abre com dois cliques, sem quem recebe instalar nada. Com ícone próprio e sem os seus dados.

Seu app ficou bom e alguém pediu uma cópia. A pessoa não precisa instalar o rio nem ver código. Neste tutorial, você faz uma **calculadora de preço** e a transforma em um programa:

@demo

## 1. O app

Esta calculadora não guarda nada. `state` é o que está na tela, e o resultado muda enquanto você digita:

```text
app "Preço Certo"
  currency: BRL

state material = "40"
state horas = "3"
state valor_hora = "35"
state lucro = "20"

function custo()
  return number(material) + number(horas) * number(valor_hora)

function preço()
  return custo() * (1 + number(lucro) / 100)

screen "Calculadora"
  title: "Quanto cobrar?"
  grid: 2
    column
      text: "Material"
      input: material, "40"
    column
      text: "Horas de trabalho"
      input: horas, "3"
    column
      text: "Valor da sua hora"
      input: valor_hora, "35"
    column
      text: "Lucro em %"
      input: lucro, "20"
  number: "Custo", money(custo())
  number: "Cobre", money(preço())
  button: "Copiar o preço" do copy(money(preço()))
```

## 2. Escolha o ícone

Uma imagem quadrada, em PNG, fica melhor. Se você não escolher nenhuma, o programa usa o ícone do rio.

## 3. Exporte

1. Abra o app no rio e vá em **Arquivo**, **Exportar o app**.
2. Escolha **Windows** ou **Linux**. Dá para fazer um para o outro sistema também.
3. Escolha a imagem e clique em **Exportar**.

O resultado é um arquivo só, com o nome do app.

## 4. Envie

- **Mande por um link**, como Google Drive ou Dropbox. Muitos emails e aplicativos de conversa bloqueiam programas.
- **No Windows**, pode aparecer um aviso, porque o programa não tem assinatura digital. A pessoa clica em **Mais informações** e em **Executar assim mesmo**. Avise antes, para ela saber que é seu.
- **No Linux**, se não abrir, ela precisa permitir a execução nas propriedades do arquivo.

## O que vai junto, e o que não vai

O código e as imagens do app vão. **Os seus dados, as suas senhas e as suas chaves nunca vão.** Quem recebe começa com o app vazio, e o que a pessoa cadastrar fica no computador dela.

Quando você melhorar o app, exporte e envie de novo. Os dados da pessoa continuam lá, porque o rio reconhece que é o mesmo app.

Se ela usa celular, exporte para a web: veja como [publicar um site](tutorials/publish-a-website).
