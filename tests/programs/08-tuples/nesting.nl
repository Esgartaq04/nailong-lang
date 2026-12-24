nailong one(t) {
    t
}

nailong main() {
    print(one((1, 2)))   // expect: (1, 2)
    print((one, print, nailong() { 1 }))   // expect: (<nailong one>, <nailong print>, <nailong>)
    print([("a\"b", [("c", nil)])])   // expect: [("a\"b", [("c", nil)])]

    let n = 1
    let make = nailong() { (n, (n + 1, [n])) }
    let n = 9
    print(make())   // expect: (1, (2, [1]))

    let t = (if true {
        let a = 1
        a
    } else { 2 }, 3
    )
    print(t)   // expect: (1, 3)
    print((1
        - 2, 3))   // expect: (-1, 3)

    print((2, one) == (3, one))   // expect: false
    print((one, 1) == 1)   // expect: false
    print((1, 2) == (1, 2, one))   // expect: false
}
