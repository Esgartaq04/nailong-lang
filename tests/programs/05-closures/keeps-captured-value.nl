nailong main() {
    let n = 10
    let add_n = nailong(x) { x + n }
    let n = 100
    print(add_n(1))   // expect: 11
    print(n)          // expect: 100
}
