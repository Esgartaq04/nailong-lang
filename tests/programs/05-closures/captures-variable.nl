nailong main() {
    let n = 10
    let add_n = nailong(x) { x + n }
    print(add_n(1))       // expect: 11
    print(add_n(2))       // expect: 12
    let greeting = "hi "
    let greet = nailong(name) { greeting + name }
    print(greet("ana"))   // expect: hi ana
}
