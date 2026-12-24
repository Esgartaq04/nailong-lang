nailong fib(n) {
    if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
}

nailong main() {
    print(fib(0))    // expect: 0
    print(fib(1))    // expect: 1
    print(fib(15))   // expect: 610
}
