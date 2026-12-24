// Key, then value, entry by entry. A bad key stops before its value runs.
nailong say(x) {
    print(x)
    x
}

nailong main() {
    let m = %{say(2) => say("b"), say(1) => say("a")}
    // expect: 2
    // expect: b
    // expect: 1
    // expect: a
    print(%{say(3) => 0, nailong() { 1 } => say("never")})   // expect: 3
    // expect error: 13:26: type error
}
