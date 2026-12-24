// A chain far longer than the recursion that builds it, then freed.
nailong wrap(f, n) {
    if n == 1 { nailong() { f() } } else {
        wrap(wrap(f, n / 2), n - n / 2)
    }
}

nailong main() {
    print(wrap(nailong() { "bottom" }, 1000)())   // expect: bottom
    let chain = wrap(nailong() { 1 }, 100000)
    let chain = nil
    print(chain)                                  // expect: nil
}
