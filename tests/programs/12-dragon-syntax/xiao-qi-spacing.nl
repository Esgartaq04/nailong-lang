// Never called: these only have to parse.
nailong spaces() {
    xiao   qi {
        message -> message
    }
}

nailong tab() {
    xiao	qi {
        message -> message
    }
}

nailong two_names() {
    let xiao = "first"
    let qi = "second"
    xiao
    qi
}

nailong main() {
    print(two_names())   // expect: second
}
