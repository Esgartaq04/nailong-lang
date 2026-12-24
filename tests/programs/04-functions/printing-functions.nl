nailong add(a, b) { a + b }

nailong main() {
    print(add)               // expect: <nailong add>
    print(str(add) + "!")    // expect: <nailong add>!
    let f = add
    print(f)                 // expect: <nailong add>
}
