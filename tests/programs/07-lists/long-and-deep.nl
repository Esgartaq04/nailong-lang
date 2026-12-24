nailong range(from, to) {
    if from > to { [] } else { [from | range(from + 1, to)] }
}

// Nests acc n lists deeper. Halving keeps the recursion shallow.
nailong nest(acc, n) {
    if n == 1 { [acc] } else { nest(nest(acc, n / 2), n - n / 2) }
}

nailong main() {
    let long = range(1, 10000)
    print(len(long))   // expect: 10000
    print(long == range(1, 10000))   // expect: true
    let deep = nest([], 200000)
    print(deep == nest([], 200000))   // expect: true
    print(len(str(deep)))   // expect: 400002
}
