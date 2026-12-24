nailong main() {
    let x = 1
    if true {
        let x = x + 1
        let x = x + 1
        if true {
            let x = x * 10
            let y = x
            print(y)        // expect: 30
        }
        print(x)            // expect: 3
        let y = "mine"
        print(y)            // expect: mine
    }
    print(x)                // expect: 1
    let y = "new"
    print(y)                // expect: new
}
