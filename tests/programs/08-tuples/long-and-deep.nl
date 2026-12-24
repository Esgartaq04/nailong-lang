// Puts acc inside n more levels of tuples and lists. Halving keeps the recursion shallow.
nailong nest(acc, n) {
    if n == 1 { (0, [(acc, 1)]) } else { nest(nest(acc, n / 2), n - n / 2) }
}

// The same through closures, which can't be compared or printed inside.
nailong wrap(acc, n) {
    if n == 1 { (nailong() { acc }, 0) } else { wrap(wrap(acc, n / 2), n - n / 2) }
}

nailong main() {
    let deep = nest(nil, 20000)
    print(deep == nest(nil, 20000))   // expect: true
    print(deep == nest(true, 20000))   // expect: false
    print(len(str(deep)))   // expect: 240003
    let wrapped = wrap(deep, 20000)
    print(wrapped == 1)   // expect: false
}
