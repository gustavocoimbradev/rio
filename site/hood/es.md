rio es un lenguaje interpretado y declarativo. Esta página es su README técnico: qué es, qué pasa con un archivo `.rio`, qué se genera a partir de él y cómo se hizo el programa.

## En resumen

| | |
|---|---|
| Paradigma | Declarativo, con bloques imperativos en `action` y `function` |
| Ejecución | Interpretada, recorriendo el árbol. Sin compilación y sin bytecode |
| Tipos | Inferidos por los nombres al leer el archivo, revisados durante la ejecución |
| Escrito en | Rust. La interfaz es JavaScript y CSS puros |
| Código fuente | Un archivo `.rio` en UTF-8, estructurado por sangría |
| Datos | SQLite, cifrado con SQLCipher |
| Corre en | Windows, Linux y el navegador, con WebAssembly |

@map

## ¿El .rio se convierte en Rust?

No. No se escribe código Rust ni se compila nada cuando abres una app. El Rust se compiló una vez, cuando se generó el propio rio, y lo que hace es leer archivos `.rio`.

Cada línea se convierte en un valor de tipos que ya existen dentro del programa. Esta línea de una app:

@line

se convierte en esto, en la memoria. Es la salida real del parser:

@memory

A partir de ahí, un intérprete recorre ese árbol cada vez que necesita la respuesta. Es lo que hace Python con su bytecode, con un paso menos: rio ejecuta el propio árbol.

## Qué se genera a partir de un .rio

| Cuándo | Qué aparece | Dónde |
|---|---|---|
| Se abre el archivo | El árbol de la app | Solo en la memoria |
| Se ejecuta por primera vez | Una base de datos, con una tabla por cada `data`, y su clave | En la carpeta de datos de tu usuario |
| Se dibuja una pantalla | Un JSON que describe la pantalla y se convierte en HTML y CSS | En la ventana |
| Exportas para Windows | Un `.exe`: rio con tu código al final | Donde elijas |
| Exportas para Linux | Un `.AppImage`, hecho de la misma forma | Donde elijas |
| Exportas para la web | HTML, CSS, JavaScript y el motor en WebAssembly | Un archivo, o un `.zip` |

No hay carpeta de proyecto, ni `node_modules`, ni código fuente generado. Tu código va incluido tal como está, y allí también se interpreta.

## Cómo se hizo, y por qué

| Decisión | Por qué |
|---|---|
| Intérprete en vez de compilador | El cambio aparece en cuanto guardas, y nadie necesita instalar herramientas de compilación |
| Rust | Un solo programa, sin runtime, con memoria segura, que también compila a WebAssembly |
| Parser escrito a mano | Mensajes de error que dicen qué escribir en su lugar, que es lo que una IA necesita para corregirse |
| El componente web del sistema | Texto, formularios y accesibilidad de verdad, sin llevar un navegador |
| SQLite en un archivo | Nada que instalar o configurar, y un corte de luz no corrompe los datos |
| Tipos inferidos por los nombres | Menos líneas para escribir, y menos para leer |

## Arquitectura

El programa tiene dos mitades. El motor solo conoce el lenguaje: recibe código fuente y registros, y devuelve una descripción de la pantalla. Mientras calcula, solo llega al exterior por un trait, `Host`, implementado por la sesión de la app abierta.

Debajo de la sesión, cuatro módulos tocan la computadora: almacenamiento, claves, red y API. La versión del navegador cambia esos cuatro y mantiene todo lo demás.

@source src/run.rs pub trait Host {

## Líneas y tokens

La sangría es la estructura. Cada línea se convierte en un nodo, y lo que tiene debajo con sangría son sus hijos. Una línea continúa mientras haya un corchete o un `"""` abierto, así que una llamada larga no necesita ninguna marca especial.

Los tabs se rechazan y el anidamiento tiene un límite. Así, un archivo extraño termina en un mensaje, y no en un desbordamiento de pila.

En esta etapa no hay palabras clave: un `Word` puede ser un nombre o una palabra clave, y solo su posición decide.

@tokens
@source src/syntax.rs pub struct Line {

## El parser

Está escrito a mano, en descenso recursivo: una función por cada nivel de precedencia, desde `or` hasta `.nombre`. No hay generador ni biblioteca de parsing.

Las comparaciones no se encadenan, así que `a < b < c` es un error, y no una sorpresa. Un `=` solo dentro de un cálculo tiene su propio mensaje.

@tree
@grammar
@source src/syntax.rs fn mul(&mut self)

## Tipos inferidos

Una segunda pasada le da un tipo a cada campo. El tipo explícito gana. Sin él, decide la última palabra del nombre, en inglés o en portugués: `due_date` y `data_vencimento` son fechas.

Un nombre que es el plural de otro `data` se convierte en una relación. `tasks` en un proyecto es una lista de `task`, también con plurales irregulares.

@source src/lang.rs fn kind_from_name(
@source src/lang.rs fn is_plural(

## El intérprete

`eval` recorre el árbol y devuelve un `Value`. Un campo calculado no tiene columna: leerlo ejecuta su expresión con ese registro a la vista, así que nunca queda desactualizado.

Las relaciones usan un índice que se crea la primera vez y se descarta cuando cambian los registros. Con eso, `sum(tasks.hours)` para todos los proyectos es lineal, y no cuadrático.

Dos límites protegen la ventana: 30 millones de pasos por ejecución y 200 niveles de llamadas. Un campo que depende de sí mismo se detiene en el segundo.

@source src/value.rs pub enum Value {
@source src/run.rs fn of_record(
@source src/run.rs fn children(

## Del árbol a la pantalla

La página nunca recibe código de la app. Un botón llega con un número. La expresión que tiene detrás y sus variables locales se quedan en Rust, en una tabla que se rehace cada vez que se dibuja la pantalla. Un número que no está ahí se rechaza.

La página habla con Rust por un protocolo de la propia ventana, así que no hay ningún puerto abierto. `X-Seen` dice la última versión que tiene la página, y los registros solo viajan cuando hay una más nueva.

No hay virtual DOM. La pantalla nueva se arma y se compara con la que está a la vista, y lo que se está escribiendo no se toca.

@wire
@source src/ui/parts.js function morph(

## La base de datos

Cada app tiene un archivo SQLite. Los bloques `data` se comparan con las tablas que existen, y solo se crea lo que falta. Antes de cambiar una tabla, rio copia el archivo.

Las columnas no tienen tipo, porque el tipo pertenece al código y puede cambiar. Un campo quitado del código deja su columna intacta. Una relación es una columna con el nombre del dueño, como `_project`.

Los registros se leen una vez y quedan en la memoria. `PRAGMA data_version` avisa cuando otra ventana escribió en el archivo.

@tables
@source src/store.rs fn connect(

## Claves

SQLCipher cifra el archivo con una clave aleatoria de 256 bits. La clave queda a su lado, en capas: Argon2id con 128 MB, si hay contraseña, y después la protección del sistema.

En Windows, esa protección es DPAPI, atada al usuario. La entropía extra es un hash de la app, del archivo y de la computadora, así que una clave copiada a otro lugar no abre. En Linux, la última capa es una clave que solo el usuario puede leer, lo que es más débil.

La copia para llevar es otro formato, que depende solo de la contraseña.

@lock
@source src/vault.rs fn seal_about(
@copy

## La red

`connects` es una lista de hosts, que se revisa en cada petición, y no solo en la primera. Las credenciales en la dirección se rechazan, y HTTP sin cifrar solo funciona para esta computadora.

El permiso se guarda con la lista exacta que la persona aceptó. Si el código pide un host más, la respuesta deja de valer y rio pregunta de nuevo.

@source src/net.rs pub fn allowed(
@source src/session.rs fn wants(

## Archivos exportados

Una app exportada es el propio rio con la app al final. Al iniciar, lee sus últimos 16 bytes: un tamaño y una marca. Si la marca está ahí, abre esa app en vez del editor.

Un `.AppImage` suele tener un runtime que monta un disco con FUSE. Aquí el ELF ya es el programa entero, así que no se monta nada. El SquashFS solo existe para las herramientas que buscan un ícono y un `.desktop`, y rio lo escribe byte a byte, incluso en Windows.

@exe
@image
@source src/program.rs pub fn embedded(

## WebAssembly

El motor se compila a `wasm32-wasip1` desde los mismos archivos, incluidos por su ruta. Solo se cambian cuatro módulos: almacenamiento en la memoria, sin bóveda, sin API y con peticiones hechas por el navegador.

No hay `wasm-bindgen`. La frontera son tres funciones y una línea de JSON. La respuesta llega en un `u64`, con la dirección en la mitad alta y el tamaño en la mitad baja.

@modules
@source site/engine/src/lib.rs pub unsafe extern "C" fn ask(
@call

## Dependencias

| Parte | Usa |
|---|---|
| Ventana | `tao` y `wry`, sobre WebView2 y WebKitGTK |
| Base de datos | `rusqlite` con SQLCipher |
| Cifrado | `argon2`, `chacha20poly1305`, `sha2`, `getrandom` |
| HTTP | `ureq` para pedir, `tiny_http` para responder |
| Interfaz | JavaScript y CSS, sin framework |

El código está en https://github.com/gustavocoimbradev/rio, con licencia MIT.
