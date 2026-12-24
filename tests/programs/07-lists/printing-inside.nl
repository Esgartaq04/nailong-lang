nailong f() {
    1
}

nailong main() {
    print([nil, true, false, -1, ""])   // expect: [nil, true, false, -1, ""]
    print([f, print, len, nailong() { 1 }])   // expect: [<nailong f>, <nailong print>, <nailong len>, <nailong>]
    print(str("a\"b"))   // expect: a"b
    print(str(["a\"b", ["c\\n"]]))   // expect: ["a\"b", ["c\\n"]]
    print(len(str(["\n"])))   // expect: 6
}
