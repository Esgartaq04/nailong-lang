nailong main() {
    let x = 1
    let x = x + 1
    print(x)   // expect: 2
    let y = x
    let x = x * 10
    print(x)   // expect: 20
    print(y)   // expect: 2
    let x = "now a string"
    print(x)   // expect: now a string
}
