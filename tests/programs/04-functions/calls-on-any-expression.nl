nailong add(a, b) { a + b }

nailong adder() { add }

nailong maker() { adder }

nailong main() {
    print(adder()(1, 2))                           // expect: 3
    print(maker()()(3, 4))                         // expect: 7
    print((add)(5, 6))                             // expect: 11
    print((if true { add } else { 0 })(7, 8))      // expect: 15
    print(if true { add } else { 0 }(9, 10))       // expect: 19
    print(-add(1, 2))                              // expect: -3
    print(not same(1, 2))                          // expect: true
}

nailong same(a, b) { a == b }
