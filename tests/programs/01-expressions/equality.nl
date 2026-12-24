nailong main() {
    print(1 == 1)           // expect: true
    print(1 == 2)           // expect: false
    print(1 != 2)           // expect: true
    print(1 != 1)           // expect: false
    print("a" == "a")       // expect: true
    print("a" == "b")       // expect: false
    print("a" != "b")       // expect: true
    print("a" != "a")       // expect: false
    print(true == true)     // expect: true
    print(true == false)    // expect: false
    print(true != false)    // expect: true
    print(false != false)   // expect: false
    print(nil == nil)       // expect: true
    print(nil != nil)       // expect: false
    print(1 == "1")         // expect: false
    print(1 != "1")         // expect: true
    print(0 == false)       // expect: false
    print(nil == false)     // expect: false
}
