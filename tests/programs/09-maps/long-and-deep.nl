// Maps built by recursion, one inside another as value and as key.
nailong values(n, m) {
    if n == 0 { m } else { values(n - 1, %{n => m}) }
}

nailong keys(n, m) {
    if n == 0 { m } else { keys(n - 1, %{m => n}) }
}

nailong many(n, m) {
    if n == 0 { m } else { many(n - 1, put(m, n, n)) }
}

nailong main() {
    print(values(3, %{}))   // expect: %{1 => %{2 => %{3 => %{}}}}
    print(keys(3, %{}))   // expect: %{%{%{%{} => 3} => 2} => 1}
    print(values(5000, %{}) == values(5000, %{}))   // expect: true
    let a = keys(5000, 0)
    let b = keys(5000, 1)
    print(a == b)   // expect: false
    print(get(put(put(%{}, b, "b"), a, "a"), keys(5000, 1)))   // expect: b
    print(len(many(1000, %{})))   // expect: 1000
}
