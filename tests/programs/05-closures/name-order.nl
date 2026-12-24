// Parameters and `let`s hide captured names, which hide top-level functions,
// which hide built-ins.
nailong show() { "top" }

nailong main() {
    let x = "outer"
    print(nailong(x) { x }("param"))            // expect: param
    print(nailong() { let x = "own"
        x }())                                  // expect: own
    print(nailong() { show() }())               // expect: top
    let show = nailong() { "captured" }
    print(nailong() { show() }())               // expect: captured
    let str = nailong(value) { "mine" }
    print(nailong() { str(1) }())               // expect: mine
}
