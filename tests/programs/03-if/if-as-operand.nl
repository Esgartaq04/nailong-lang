nailong main() {
    print(1 + if true { 2 } else { 3 })        // expect: 3
    print(if true { 1 } else { 2 } + 3)        // expect: 4
    print(if false { 1 } else { 2 } * 10)      // expect: 20
    print(-if true { 4 })                      // expect: -4
    print(not if true { false })               // expect: true
    print((if true { "a" }) + str(if true {
        let b = "b"
        b
    }))                                        // expect: ab
    let x = if true { 7 }
    -1
    print(x)                                   // expect: 7
    print(if if true { false } else { true } { 1 } else { 2 })   // expect: 2
}
