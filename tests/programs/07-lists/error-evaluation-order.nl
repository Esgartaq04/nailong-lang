// Items, then the rest, and only then is the rest checked.
nailong main() {
    print([print(1), print(2) | print(3)])   // expect error: 3:31: type error
    // expect: 1
    // expect: 2
    // expect: 3
}
