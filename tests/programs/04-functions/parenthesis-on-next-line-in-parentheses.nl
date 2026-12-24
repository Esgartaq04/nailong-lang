// Inside parentheses newlines don't count, so this `(` is a call.
nailong double(x) { x * 2 }

nailong main() {
    print(double
    (21))              // expect: 42
    print((double
        (1)))          // expect: 2
}
