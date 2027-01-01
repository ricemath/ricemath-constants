      *> Shared working storage of the number-form tests (forms.cob and random.cob).
      *> Each item that holds a result has a REDEFINES with the same bits, for the bit compare.
       01 status-rc        usage binary-long.
       01 idx              usage binary-long unsigned.
       01 yr1              usage binary-short unsigned.
       01 yr2              usage binary-short unsigned.
       01 got-d            usage comp-2.
       01 got-b redefines got-d usage binary-double unsigned.
       01 got2-d           usage comp-2.
       01 got2-b redefines got2-d usage binary-double unsigned.
       01 want-d           usage comp-2.
       01 want-b redefines want-d usage binary-double unsigned.
       01 want2-d          usage comp-2.
       01 want2-b redefines want2-d usage binary-double unsigned.
       01 exp1-d           usage comp-2.
       01 exp1-b redefines exp1-d usage binary-double unsigned.
       01 exp2-d           usage comp-2.
       01 exp2-b redefines exp2-d usage binary-double unsigned.
       01 gotf             usage comp-1.
       01 gotf-b redefines gotf usage binary-long unsigned.
       01 gotf2            usage comp-1.
       01 gotf2-b redefines gotf2 usage binary-long unsigned.
       01 wantf            usage comp-1.
       01 wantf-b redefines wantf usage binary-long unsigned.
       01 wantf2           usage comp-1.
       01 wantf2-b redefines wantf2 usage binary-long unsigned.
       01 expf             usage comp-1.
       01 expf-b redefines expf usage binary-long unsigned.
       01 cmp-a            usage binary-double unsigned.
       01 cmp-b            usage binary-double unsigned.
       01 cmp-w            pic 99.
       01 rel-diff         usage comp-2.
      *> Limit for a native form against the plain function: relative 1e-4.
       78 NATIVE-REL-LIMIT value 0.0001.
       01 lbl              pic x(40).
       01 why              pic x(40).
       01 seed-txt         pic x(30) value spaces.
       01 line-txt         pic x(300) value spaces.
       01 checks           pic 9(8) value 0.
       01 fails            pic 9(8) value 0.
       01 hx-in            usage binary-double unsigned.
       01 hx-out           pic x(16).
       01 hx-a             pic x(16).
       01 hx-b             pic x(16).
       01 hx-n             pic 99.
       01 hx-k             pic 99.
       01 hx-q             usage binary-double unsigned.
       01 hx-r             pic 99.
       01 hx-src           pic x(16).
       01 hx-len           pic 99.
       01 hx-val           usage binary-double unsigned.
       01 hx-c             pic 999.
