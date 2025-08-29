import math


def inv_find(search):
    current, exp = find_start(search)
    while exp >= 0:
        print(current, exp)
        current = find_next(current, exp, search)
        exp -= 1
    return current


def find_start(search):
    current = 1
    exp = 0
    inv_try = 0
    while not inv_try >= search:
        exp += 1
        current *= 10
        inv_try = inv_const(current)
    return current // 10, exp - 1


def find_next(current, exp, search):
    for i in range(10):
        if inv_const(current + get_step(i + 1, exp)) == search:
            return current + get_step(i, exp)
    return current + get_step(9, exp)


def get_step(test, exp):
    return test * 10 ** exp


def inv_const(n):
    return int(1.4 * math.log(n) ** 0.42)


if __name__ == '__main__':
    while True:
        print(inv_find(int(input())))
        print()
