nailong factorial(n) {
    if n == 0 { 1 } else { n * factorial(n - 1) }
}

nailong main() {
    print(factorial(0))    // expect: 1
    print(factorial(5))    // expect: 120
    print(factorial(20))   // expect: 2432902008176640000
}
