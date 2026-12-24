nailong add(a, b) { a + b }

nailong main() {
    print(add == 1)     // expect: false
    print(1 == add)     // expect: false
    print(add != 1)     // expect: true
    print(add == nil)   // expect: false
}
