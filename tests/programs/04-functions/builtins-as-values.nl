nailong apply(f, x) { f(x) }

nailong writer() { print }

nailong main() {
    let say = print
    say("hi")                   // expect: hi
    print(print)                // expect: <nailong print>
    print(str)                  // expect: <nailong str>
    print(apply(str, 1) + "!")  // expect: 1!
    writer()("returned")        // expect: returned
    print(print == 1)           // expect: false
}
