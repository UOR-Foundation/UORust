"""SB-22 bounded representation reference; not a translator or SDK test."""
def measure(case, x, y):
    return max((y - x, y + 1 - x, x + 1 - y, x - y)[case], 0)


def guard(case, x, y):
    return (x < y, x <= y, x >= y, x > y)[case]


def run():
    comparisons = transitions = plant_detected = 0
    for x in range(256):
        for y in range(256):
            for payload in (False, True):
                packed = ((x, y), payload)
                for case in range(4):
                    old = measure(case, x, y)
                    new = measure(case, *packed[0])
                    assert old == new
                    comparisons += 1
                    if old != measure(case, packed[0][1], packed[0][0]):
                        plant_detected += 1
                    if not guard(case, x, y):
                        continue
                    nx = x + (1 if case < 2 else -1)
                    if not 0 <= nx <= 255:
                        continue  # overflow is an independent SDK obligation
                    next_packet = ((nx, y), payload)
                    assert measure(case, nx, y) < old
                    assert measure(case, *next_packet[0]) < new
                    assert next_packet[1] == payload
                    transitions += 1
    assert (comparisons, transitions, plant_detected) == (524288, 262140, 522240)
    print(comparisons, transitions, plant_detected)


if __name__ == "__main__":
    run()
