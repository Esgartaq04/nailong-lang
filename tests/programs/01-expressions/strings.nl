nailong main() {
    print("hello")                        // expect: hello
    print("")                             // expect:
    print("nai" + "long")                 // expect: nailong
    print("a" + "b" + "c")                // expect: abc
    print("é龙")                          // expect: é龙
    print("é" + "龙")                     // expect: é龙
    print(str(12) + "!")                  // expect: 12!
    print(str(-5))                        // expect: -5
    print(str("bare"))                    // expect: bare
    print(str(true) + " " + str(nil))     // expect: true nil
}
