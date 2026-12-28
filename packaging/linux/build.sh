#!/bin/bash
# Makes target/linux/rio-linux: rio with its window, in one file. Run it in the container of the Dockerfile here,
# after site/build.py, which makes the page that apps for the web are made of.
#
# A program normally doesn't even start when a library is missing. Not every Linux has WebKitGTK, so rio is linked
# twice: the second time with small jumps in the place of what comes from GTK and WebKit, and those libraries are
# looked for when rio starts. Without them it uses the browser.
set -euo pipefail
cd "$(dirname "$0")/../.."
out=target/linux
system=x86_64-unknown-linux-gnu
# Not PIE, because file managers only open with a double-click what is marked as a program.
export RUSTFLAGS="--remap-path-prefix=$HOME=/build --remap-path-prefix=$PWD=/rio -C relocation-model=static"
cargo build --locked --release --features window --target $system --target-dir $out
exe=$out/$system/release/rio

base='^(libc|libm|libdl|libpthread|librt|libgcc_s|ld-linux-x86-64)\.so'
needed=$(objdump -p $exe | awk '$1 == "NEEDED" { print $2 }' | grep -vE "$base")
files=$(for l in $needed; do ldconfig -p | awk -v l="$l" '$1 == l && /x86-64/ { print $NF; exit }'; done)
nm -D --undefined-only $exe | awk '{ sub(/@.*/, "", $2); print $2 }' | sort -u > $out/wanted
for f in $files; do nm -D --defined-only "$f"; done | awk '{ sub(/@.*/, "", $3); print $3, $2 }' | sort -u > $out/given
join $out/wanted $out/given > $out/found
if awk '$2 !~ /^[TWi]$/ { print "rio uses data of a library, which a jump can not replace: " $1; bad = 1 } END { exit bad }' $out/found; then :; else exit 1; fi
names=$(awk '{ print $1 }' $out/found | sort -u)

{
  echo '#define _GNU_SOURCE'
  echo '#include <dlfcn.h>'
  echo '#include <stdlib.h>'
  echo 'static const char *const libraries[] = {'; printf '"%s",\n' $needed; echo '0};'
  echo 'static const char *const names[] = {'; printf '"%s",\n' $names; echo '0};'
  echo "__attribute__((visibility(\"hidden\"))) void *rio_jumps[$(wc -w <<< "$names")];"
  cat <<'C'
__attribute__((constructor)) static void look(void) {
    int missing = 0;
    for (int i = 0; libraries[i]; i++) missing |= !dlopen(libraries[i], RTLD_LAZY | RTLD_GLOBAL);
    for (int i = 0; names[i]; i++) {
        rio_jumps[i] = missing ? 0 : dlsym(RTLD_DEFAULT, names[i]);
        if (!rio_jumps[i]) { missing = 1; rio_jumps[i] = (void *)abort; }
    }
    if (missing) setenv("RIO_NO_WINDOW", "1", 1);
}
C
  i=0
  for n in $names; do
    echo "__asm__(\".text\\n.globl $n\\n.hidden $n\\n.type $n,@function\\n$n: jmp *rio_jumps+$((8 * i))(%rip)\\n\");"
    i=$((i + 1))
  done
} > $out/jumps.c
cc -O2 -fno-pic -c $out/jumps.c -o $out/jumps.o
cargo rustc --locked --release --features window --target $system --target-dir $out -- -C link-arg=$PWD/$out/jumps.o -C link-arg=-Wl,--as-needed
left=$(objdump -p $exe | awk '$1 == "NEEDED" { print $2 }' | grep -vE "$base" || true)
[ -z "$left" ] || { echo "rio still needs: $left"; exit 1; }
cp $exe $out/rio-linux
ls -l $out/rio-linux
