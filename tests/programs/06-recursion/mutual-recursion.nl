nailong even(n) {
    if n == 0 { true } else { odd(n - 1) }
}

nailong odd(n) {
    if n == 0 { false } else { even(n - 1) }
}

nailong main() {
    print(even(10))   // expect: true
    print(odd(10))    // expect: false
    print(even(7))    // expect: false
    print(odd(7))     // expect: true
}
