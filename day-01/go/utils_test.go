package main

import (
	"testing"
)

func TestRotateDial(t *testing.T) {
	d := 0

	d = RotateDial(1, 1)
	if d != 2 {
		t.Errorf("01 + 01 != 02; d = %d", d)
	}

	d = RotateDial(1, -1)
	if d != 0 {
		t.Errorf("01 - 01 != 00; d = %d", d)
	}

	d = RotateDial(99, 1)
	if d != 0 {
		t.Errorf("99 + 01 != 00; d = %d", d)
	}

	d = RotateDial(0, -1)
	if d != 99 {
		t.Errorf("00 - 01 != 99; d = %d", d)
	}

	d = RotateDial(50, 200)
	if d != 50 {
		t.Errorf("50 + 200 != 50; d = %d", d)
	}

	d = RotateDial(50, -200)
	if d != 50 {
		t.Errorf("50 - 200 != 50; d = %d", d)
	}
}
