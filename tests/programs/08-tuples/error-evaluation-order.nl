nailong say(x) {
    print(x)
    x
}

nailong main() {
    (say("a"), say("b"), 1 / 0, say("c"))
    // expect: a
    // expect: b
    // expect error: 7:28: division by zero
}
