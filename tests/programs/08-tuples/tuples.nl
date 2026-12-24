nailong pair(a, b) {
    (a, b)
}

nailong main() {
    print((1, 2))   // expect: (1, 2)
    print(pair("a", nil))   // expect: ("a", nil)
    print((true, "x\ny", -3))   // expect: (true, "x\ny", -3)
    print(str((1, "a")) + "!")   // expect: (1, "a")!
    let t = (
        1,
        2,
        3
    )
    print(t)   // expect: (1, 2, 3)

    print(((1, 2), (3, (4, 5))))   // expect: ((1, 2), (3, (4, 5)))
    print([(1, [2, 3]), ([], 4)])   // expect: [(1, [2, 3]), ([], 4)]

    print((1, 2) == (1, 2))   // expect: true
    print((1, 2) != (1, 2))   // expect: false
    print((1, 2) == (2, 1))   // expect: false
    print((1, 2) == (1, 2, 3))   // expect: false
    print((1, (2, "a")) == pair(1, pair(2, "a")))   // expect: true
    print((1, 2) == [1, 2])   // expect: false
    print((1, pair) == (2, pair))   // expect: false

    print((5))   // expect: 5
    print((5) == 5)   // expect: true
    print((5) + 1)   // expect: 6
}
