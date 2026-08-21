program FunctionScopeTest

function first(x) {
    return x
}

function second(y) {
    return y
}

function main() {
    let a = first(10)
    let b = second(20)
    print(a)
    print(b)
}
