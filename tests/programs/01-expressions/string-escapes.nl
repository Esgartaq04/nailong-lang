nailong main() {
    print("left\tright")    // expect: left	right
    print("first\nsecond")
    // expect: first
    // expect: second
    print("back\\slash")    // expect: back\slash
    print("say \"hi\"")     // expect: say "hi"

    // A carriage return sorts after a newline and before a space.
    print("\n" < "\r")      // expect: true
    print("\r" < " ")       // expect: true
    print("\r" == "r")      // expect: false
}
