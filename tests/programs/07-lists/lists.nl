// A list nested n levels deeper than acc.
nailong nest(n, acc) {
    if n == 0 { acc } else { nest(n - 1, [acc]) }
}

nailong range(from, to) {
    if from > to { [] } else { [from | range(from + 1, to)] }
}

nailong build_and_drop() {
    let deep = nest(5000, [])
    print(len(deep))
}

nailong main() {
    let xs = [
        1,
        2,
        3
    ]
    print(xs)   // expect: [1, 2, 3]
    print([])   // expect: []
    print([[1, 2], [], [[3]]])   // expect: [[1, 2], [], [[3]]]
    print(str([1, 2]) + "!")   // expect: [1, 2]!

    print([1, 2 | [3]])   // expect: [1, 2, 3]
    print([1 | []])   // expect: [1]
    let rest = [3, 4]
    let more = [1, 2 | rest]
    print(more)   // expect: [1, 2, 3, 4]
    print(rest)   // expect: [3, 4]

    print(len([]))   // expect: 0
    print(len(xs))   // expect: 3
    print(len([[1, 2], [3]]))   // expect: 2
    print(len("é龙"))   // expect: 2

    print(xs == [1, 2, 3])   // expect: true
    print(xs != [1, 2, 3])   // expect: false
    print([1, [2]] == [1, [2]])   // expect: true
    print([1, 2] == [2, 1])   // expect: false
    print([1, 2] == [1, 2, 3])   // expect: false
    print([] == [])   // expect: true
    print([1] == 1)   // expect: false

    print(["a\n"])   // expect: ["a\n"]
    print(["\t\r", "\\", "\"", "é龙"])   // expect: ["\t\r", "\\", "\"", "é龙"]

    print(range(1, 5))   // expect: [1, 2, 3, 4, 5]

    build_and_drop()   // expect: 1
    let kept = nest(5000, [])
    print("done")   // expect: done
}
