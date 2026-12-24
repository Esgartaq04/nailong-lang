// A closure can't see the name it is stored in, only an older one.
nailong g(n) { "top " + str(n) }

nailong main() {
    let f = nailong(n) { "old " + str(n) }
    let f = nailong(n) { f(n + 1) }
    print(f(1))                     // expect: old 2
    let g = nailong(n) { g(n + 1) }
    print(g(1))                     // expect: top 2
}
