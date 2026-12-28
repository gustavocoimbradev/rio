rio é uma linguagem interpretada e declarativa. Esta página é o README técnico dela: o que é, o que acontece com um arquivo `.rio`, o que é gerado a partir dele e como o programa foi feito.

## Em resumo

| | |
|---|---|
| Paradigma | Declarativo, com blocos imperativos em `action` e `function` |
| Execução | Interpretada, percorrendo a árvore. Sem compilação e sem bytecode |
| Tipos | Inferidos pelos nomes na leitura do arquivo, conferidos durante a execução |
| Escrita em | Rust. A interface é JavaScript e CSS puros |
| Código-fonte | Um arquivo `.rio` em UTF-8, estruturado por indentação |
| Dados | SQLite, criptografado com SQLCipher |
| Roda em | Windows, Linux e navegador, com WebAssembly |

@map

## O .rio vira Rust?

Não. Nenhum código Rust é escrito e nada é compilado quando você abre um app. O Rust foi compilado uma vez, quando o próprio rio foi gerado, e o que ele faz é ler arquivos `.rio`.

Cada linha vira um valor de tipos que já existem dentro do programa. Esta linha de um app:

@line

vira isto, na memória. É a saída real do parser:

@memory

Daí em diante, um interpretador percorre essa árvore cada vez que precisa da resposta. É o que o Python faz com o bytecode dele, com uma etapa a menos: rio executa a própria árvore.

## O que é gerado a partir de um .rio

| Quando | O que aparece | Onde |
|---|---|---|
| O arquivo abre | A árvore do app | Só na memória |
| Ele roda pela primeira vez | Um banco de dados, com uma tabela para cada `data`, e a chave dele | Na pasta de dados do seu usuário |
| Uma tela é desenhada | Um JSON que descreve a tela e vira HTML e CSS | Na janela |
| Você exporta para Windows | Um `.exe`: rio com o seu código no final | Onde você escolher |
| Você exporta para Linux | Um `.AppImage`, feito do mesmo jeito | Onde você escolher |
| Você exporta para a web | HTML, CSS, JavaScript e o motor em WebAssembly | Um arquivo, ou um `.zip` |

Não há pasta de projeto, `node_modules` nem código-fonte gerado. O seu código vai junto como está, e lá também é interpretado.

## Como foi feita, e por quê

| Escolha | Por quê |
|---|---|
| Interpretador em vez de compilador | A mudança aparece assim que você salva, e ninguém precisa instalar ferramentas de compilação |
| Rust | Um só programa, sem runtime, com memória segura, que também compila para WebAssembly |
| Parser escrito à mão | Mensagens de erro que dizem o que escrever no lugar, que é o que uma IA precisa para se corrigir |
| O componente web do sistema | Texto, formulários e acessibilidade de verdade, sem levar um navegador junto |
| SQLite em um arquivo | Nada para instalar ou configurar, e uma queda de energia não corrompe os dados |
| Tipos inferidos pelos nomes | Menos linhas para escrever, e menos para ler |

## Arquitetura

O programa tem duas metades. O motor só conhece a linguagem: recebe código-fonte e registros, e devolve uma descrição da tela. Enquanto calcula, ele só alcança o lado de fora por um trait, `Host`, implementado pela sessão do app aberto.

Abaixo da sessão, quatro módulos tocam o computador: armazenamento, chaves, rede e API. A versão do navegador troca esses quatro e mantém todo o resto.

@source src/run.rs pub trait Host {

## Linhas e tokens

A indentação é a estrutura. Cada linha vira um nó, e o que está recuado embaixo vira seus filhos. Uma linha continua enquanto houver um colchete ou um `"""` aberto, então uma chamada longa não precisa de marca especial.

Tabs são recusados e o aninhamento tem limite. Assim, um arquivo estranho termina em mensagem, e não em estouro de pilha.

Nesta etapa não há palavras-chave: um `Word` pode ser nome ou palavra-chave, e só a posição decide.

@tokens
@source src/syntax.rs pub struct Line {

## O parser

É escrito à mão, em descida recursiva: uma função para cada nível de precedência, de `or` até `.nome`. Não há gerador nem biblioteca de parsing.

Comparações não se encadeiam, então `a < b < c` é um erro, e não uma surpresa. Um `=` sozinho dentro de um cálculo tem mensagem própria.

@tree
@grammar
@source src/syntax.rs fn mul(&mut self)

## Tipos inferidos

Uma segunda passada dá um tipo a cada campo. O tipo explícito vence. Sem ele, quem decide é a última palavra do nome, em inglês ou português: `due_date` e `data_vencimento` são datas.

Um nome que é o plural de outro `data` vira uma relação. `tasks` em um projeto é uma lista de `task`, inclusive com plurais irregulares.

@source src/lang.rs fn kind_from_name(
@source src/lang.rs fn is_plural(

## O interpretador

`eval` percorre a árvore e devolve um `Value`. Um campo calculado não tem coluna: ler o campo executa a expressão com aquele registro em vista, então ele nunca fica desatualizado.

As relações usam um índice criado no primeiro uso e descartado quando os registros mudam. Com isso, `sum(tasks.hours)` para todos os projetos é linear, e não quadrático.

Dois limites protegem a janela: 30 milhões de passos por execução e 200 níveis de chamadas. Um campo que depende de si mesmo para no segundo.

@source src/value.rs pub enum Value {
@source src/run.rs fn of_record(
@source src/run.rs fn children(

## Da árvore à tela

A página nunca recebe código do app. Um botão chega com um número. A expressão por trás dele e suas variáveis locais ficam em Rust, em uma tabela refeita a cada desenho da tela. Um número que não está lá é recusado.

A página fala com Rust por um protocolo da própria janela, então não há porta aberta. `X-Seen` diz a última versão que a página tem, e os registros só viajam quando há uma mais nova.

Não há virtual DOM. A tela nova é montada e comparada com a que está na janela, e o que está sendo digitado não é tocado.

@wire
@source src/ui/parts.js function morph(

## O banco de dados

Cada app tem um arquivo SQLite. Os blocos `data` são comparados com as tabelas que existem, e só o que falta é criado. Antes de alterar uma tabela, rio copia o arquivo.

As colunas não têm tipo, porque o tipo pertence ao código e pode mudar. Um campo retirado do código deixa a coluna intacta. Uma relação é uma coluna com o nome do dono, como `_project`.

Os registros são lidos uma vez e ficam na memória. `PRAGMA data_version` avisa quando outra janela gravou no arquivo.

@tables
@source src/store.rs fn connect(

## Chaves

O SQLCipher criptografa o arquivo com uma chave aleatória de 256 bits. A chave fica ao lado dele, em camadas: Argon2id com 128 MB, se houver senha, e depois a proteção do sistema.

No Windows, essa proteção é a DPAPI, presa ao usuário. A entropia extra é um hash do app, do arquivo e do computador, então uma chave copiada para outro lugar não abre. No Linux, a última camada é uma chave que só o usuário consegue ler, o que é mais fraco.

A cópia para levar embora é outro formato, que depende só da senha.

@lock
@source src/vault.rs fn seal_about(
@copy

## A rede

`connects` é uma lista de hosts, conferida em toda requisição, e não só na primeira. Credenciais no endereço são recusadas, e HTTP sem criptografia só funciona para este computador.

A permissão é guardada junto com a lista exata que a pessoa aceitou. Se o código pedir mais um host, a resposta deixa de valer e rio pergunta de novo.

@source src/net.rs pub fn allowed(
@source src/session.rs fn wants(

## Arquivos exportados

Um app exportado é o próprio rio com o app no final. Ao iniciar, ele lê os seus últimos 16 bytes: um tamanho e uma marca. Se a marca estiver lá, abre aquele app em vez do editor.

Um `.AppImage` costuma ter um runtime que monta um disco com FUSE. Aqui o ELF já é o programa inteiro, então nada é montado. O SquashFS só existe para as ferramentas que procuram um ícone e um `.desktop`, e rio o escreve byte a byte, até no Windows.

@exe
@image
@source src/program.rs pub fn embedded(

## WebAssembly

O motor é compilado para `wasm32-wasip1` a partir dos mesmos arquivos, incluídos pelo caminho. Só quatro módulos são trocados: armazenamento na memória, sem cofre, sem API e com requisições feitas pelo navegador.

Não há `wasm-bindgen`. A fronteira são três funções e uma linha de JSON. A resposta vem em um `u64`, com o endereço na metade alta e o tamanho na metade baixa.

@modules
@source site/engine/src/lib.rs pub unsafe extern "C" fn ask(
@call

## Dependências

| Parte | Usa |
|---|---|
| Janela | `tao` e `wry`, sobre WebView2 e WebKitGTK |
| Banco de dados | `rusqlite` com SQLCipher |
| Criptografia | `argon2`, `chacha20poly1305`, `sha2`, `getrandom` |
| HTTP | `ureq` para pedir, `tiny_http` para responder |
| Interface | JavaScript e CSS, sem framework |

O código está em https://github.com/gustavocoimbradev/rio, sob a licença MIT.
