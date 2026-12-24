nailong kind(v) {
    match v {
        1 -> "literal"
        "f" -> "string"
        [1] -> "list"
        (_, _) -> "pair"
        _ -> "other"
    }
}

nailong main() {
    // A function fits no literal, and is no error.
    print(kind(print))   // expect: other
    print(kind([print]))   // expect: other
    print(kind((print, 1, 2)))   // expect: other
    print(kind((print, len)))   // expect: pair

    print((match -1 {
        1 -> "plus"
        -1 ->

            "minus"
    }))   // expect: minus

    print([match (1, [2, 3]) {
        (
            (a),
            [b
            | c]
        ) -> (a, b, c)
    }, 4])   // expect: [(1, 2, [3]), 4]

    print(match [1, 2] { [_, _ | []] -> "exactly two" })   // expect: exactly two
    print(match [1] { [a | [b | c]] -> "no"
        [_ | _] -> "yes"
    })   // expect: yes

    let count = match match 1 { _ -> 2 } {
        2 -> nailong() { "called" }
    }()
    print(count)   // expect: called

    // The value is worked out once.
    match print("once") {   // expect: once
        1 -> 1
        nil -> print("nil")   // expect: nil
    }
}
