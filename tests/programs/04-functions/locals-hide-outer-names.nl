nailong value() { "function" }

nailong show(value) { value }

nailong main() {
    print(show("parameter"))   // expect: parameter
    print(value())             // expect: function
    let value = "local"
    print(value)               // expect: local
    let str = "local str"
    print(str)                 // expect: local str
}
