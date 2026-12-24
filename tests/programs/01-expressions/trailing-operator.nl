nailong main() {
    // A newline after a binary operator does not end the statement.
    1 +
        2
    2 *
        3
    "a" ==
        "a"
    true and
        print("right side ran") == nil   // expect: right side ran
    print("done")                        // expect: done
}
