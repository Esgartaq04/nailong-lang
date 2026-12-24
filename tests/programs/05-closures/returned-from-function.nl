nailong make(n) {
    nailong(x) { x + n }
}

nailong main() {
    let add_one = make(1)
    let add_ten = make(10)
    print(add_one(5))     // expect: 6
    print(add_ten(5))     // expect: 15
    print(make(1)(2))     // expect: 3
}
