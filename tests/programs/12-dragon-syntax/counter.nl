nailong counter(count) {
    xiao qi {
        (:add, n)    -> counter(count + n)
        (:get, from) -> {
            from <- count
            counter(count)
        }
    }
}

nailong main() {
    print("starting")   // expect: starting
    let c = baobaolong counter(0)   // expect error: 13:13: dragons arrive in stage 2
    c <- (:add, 5)
    c <- (:add, 2)
    c <- (:get, self())

    xiao qi {
        total -> print("total is " + str(total))
    }
}
