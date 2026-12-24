nailong main() {
    print(1 < 2)        // expect: true
    print(2 <= 2)       // expect: true
    print(3 > 4)        // expect: false
    print(4 >= 4)       // expect: true
    print(-1 < 0)       // expect: true
    print("a" < "b")    // expect: true
    print("b" < "a")    // expect: false
    print("a" < "ab")   // expect: true
    print("Z" < "a")    // expect: true
    print("b" > "a")    // expect: true
    print("a" <= "a")   // expect: true
    print("a" >= "b")   // expect: false
}
