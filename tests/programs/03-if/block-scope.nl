nailong main() {
    let x = "outer"
    if true {
        print(x)   // expect: outer
        let x = "inner"
        print(x)   // expect: inner
    }
    print(x)       // expect: outer
    if false { 0 } else {
        let x = "else"
        print(x)   // expect: else
    }
    print(x)       // expect: outer
}
