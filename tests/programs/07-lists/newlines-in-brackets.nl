nailong main() {
    let rest = [3]
    let xs = [
        1
        , 2 |

        rest
    ]
    print(xs)   // expect: [1, 2, 3]
    print([1 +
        2, [
        4
        -1
    ]])   // expect: [3, [3]]
    // Inside a block, newlines end lines again.
    print([if true {
        let a = 1
        a
    }, 2])   // expect: [1, 2]
    print([1] !=
        [1])   // expect: false
}
