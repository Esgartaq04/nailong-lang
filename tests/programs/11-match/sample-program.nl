nailong sum(list) {
    match list {
        []      -> 0
        [h | t] -> h + sum(t)
    }
}

nailong main() {
    let add = nailong(a, b) { a + b }
    let ages = %{"ana" => 31, :bo => 7}
    let reply = (:ok, sum([1, 2, 3]))

    match reply {
        (:ok, n) -> print("sum is " + str(add(n, 1)))   // expect: sum is 7
        _        -> print("no")
    }
}
