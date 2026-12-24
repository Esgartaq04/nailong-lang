nailong adder(pair) {
    match pair {
        (a, b) -> nailong() { a + b }
    }
}

nailong main() {
    print(adder((1, 2))())   // expect: 3

    let x = 10
    let y = 20
    // The value and the second arm mean the outer names, the first arm its own `x`.
    let pick = nailong(v) {
        match (v, y) {
            (0, x) -> nailong() { x + 1 }
            _ -> nailong() { x + y }
        }
    }
    print(pick(0)())   // expect: 21
    print(pick(1)())   // expect: 30

    let rest = match [1, 2, 3] {
        [_ | t] -> nailong() { nailong() { t } }
    }
    print(rest()())   // expect: [2, 3]
}
