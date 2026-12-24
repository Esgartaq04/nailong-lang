nailong describe(value) {
    match value {
        0 -> "zero"
        -7 -> "minus seven"
        "hi" -> "greeting"
        true -> "yes"
        false -> "no"
        nil -> "nothing"
        :ok -> "atom"
        (a, b) -> "pair " + str(a) + " " + str(b)
        [] -> "empty"
        [x] -> "one " + str(x)
        [x, y] -> "two " + str(x + y)
        [1, 2, 3] -> "counting"
        _ -> "other"
    }
}

nailong split(list) {
    match list {
        [h | t] -> (h, t)
        [] -> :none
    }
}

nailong two_or_more(list) {
    match list {
        [a, b | t] -> (a, b, t)
        _ -> "short"
    }
}

nailong main() {
    print(describe(0))   // expect: zero
    print(describe(-7))   // expect: minus seven
    print(describe(7))   // expect: other
    print(describe("hi"))   // expect: greeting
    print(describe("0"))   // expect: other
    print(describe(true))   // expect: yes
    print(describe(false))   // expect: no
    print(describe(nil))   // expect: nothing
    print(describe(:ok))   // expect: atom
    print(describe((1, "a")))   // expect: pair 1 a
    print(describe((1, 2, 3)))   // expect: other
    print(describe([]))   // expect: empty
    print(describe([5]))   // expect: one 5
    print(describe([5, 6]))   // expect: two 11
    print(describe([1, 2, 3]))   // expect: counting
    print(describe([1, 2, 3, 4]))   // expect: other

    print(split([1, 2, 3]))   // expect: (1, [2, 3])
    print(split([9]))   // expect: (9, [])
    print(split([]))   // expect: :none

    print(two_or_more([1, 2, 3, 4]))   // expect: (1, 2, [3, 4])
    print(two_or_more([1, 2]))   // expect: (1, 2, [])
    print(two_or_more([1]))   // expect: short

    let first = match 5 {
        x -> "name " + str(x)
        5 -> "literal"
    }
    print(first)   // expect: name 5

    let nested = match (:ok, [(1, "a"), (2, "b")]) {
        (:error, why) -> why
        (:ok, [(1, name), (n, _) | rest]) -> name + " " + str(n) + " " + str(rest)
        _ -> "other"
    }
    print(nested)   // expect: a 2 []

    let skipped = match (1, 2) {
        (_, _) ->
            "both ignored"
    }
    print(skipped)   // expect: both ignored

    let doubled = match (2, 3) {
        (a, b) -> {
            let total = a + b
            total * 2
        }
    }
    print(doubled)   // expect: 10

    let x = "outer"
    let got = match 5 {
        x -> x + 1
    }
    print(got)   // expect: 6
    print(x)   // expect: outer
    match 1 {
        _ -> {
            let x = "inner"
            print(x)   // expect: inner
        }
    }
    print(x)   // expect: outer

    print(match 2 {
        1 -> "one"
        2 -> "two"
    })   // expect: two
}
