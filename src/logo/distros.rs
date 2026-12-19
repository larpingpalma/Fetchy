use crate::color::Rgb;

pub struct DistroSpec {
    pub id: &'static str,
    pub display_name: &'static str,
    pub colors: &'static [Rgb],
    pub ascii: &'static str,
    /// Clean solid silhouette ('#' = solid, '.'/' ' = empty) extruded into 3D for `spin3d`
    pub silhouette: &'static str,
}

pub const DISTROS: &[DistroSpec] = &[
    DistroSpec {
        id: "arch",
        display_name: "Arch Linux",
        colors: &[
            Rgb::new(23, 147, 209),
            Rgb::new(77, 196, 255),
            Rgb::new(150, 228, 255),
        ],
        ascii: r#"
                   -`
                  .o+`
                 `ooo/
                `+oooo:
               `+oooooo:
               -+oooooo+:
             `/:-:++oooo+:
            `/++++/+++++++:
           `/++++++++++++++:
          `/+++ooooooooooooo/`
         ./ooosssso++osssssso+`
        .oossssso-````/ossssss+`
       -osssssso.      :ssssssso.
      :osssssss/        osssso+++.
     /ossssssss/        +ssssooo/-
   `/ossssso+/:-        -:/+osssso+-
  `+sso+:-`                 `.-/+oso:
 `++:.                           `-/+/
 .`                                 `/
"#,
        silhouette: r#"
..........##..........
.........####.........
.........####.........
........######........
.......########.......
.......########.......
......##########......
.....############.....
.....############.....
....##############....
...################...
...######....######...
..######......######..
..######......######..
.#######......#######.
.######........######.
#####............#####
###................###
"#,
    },
    DistroSpec {
        id: "ubuntu",
        display_name: "Ubuntu",
        colors: &[
            Rgb::new(233, 84, 32),
            Rgb::new(247, 140, 68),
            Rgb::new(165, 55, 118),
        ],
        ascii: r#"
            .-/+oossssoo+/-.
        `:+ssssssssssssssssss+:`
      -+ssssssssssssssssssyyssss+-
    .ossssssssssssssssssdMMMNysssso.
   /ssssssssssshdmmNNmmyNMMMMhssssss/
  +ssssssssshmydMMMMMMMNddddyssssssss+
 /sssssssshNMMMyhhyyyyhmNMMMNhssssssss/
.ssssssssdMMMNhsssssssssshNMMMdssssssss.
+sssshhhyNMMNyssssssssssssyNMMMysssssss+
ossyNMMMNyMMhsssssssssssssshmmmhssssssso
ossyNMMMNyMMhsssssssssssssshmmmhssssssso
+sssshhhyNMMNyssssssssssssyNMMMysssssss+
.ssssssssdMMMNhsssssssssshNMMMdssssssss.
 /sssssssshNMMMyhhyyyyhdNMMMNhssssssss/
  +sssssssssdmydMMMMMMMMddddyssssssss+
   /ssssssssssshdmNNNNmyNMMMMhssssss/
    .ossssssssssssssssssdMMMNysssso.
      -+sssssssssssssssssyyyssss+-
        `:+ssssssssssssssssss+:`
            .-/+oossssoo+/-.
"#,
        silhouette: r#"
........######........
.....############.....
....####......####....
...###..........###...
..###....####....###..
.##....########....##.
.##...###....###...##.
#####.###....###....##
#####.##......##...###
#####.##......##...###
#####.###....###....##
.##...###....###...##.
.##....########....##.
..###....####....###..
...###..........###...
....####......####....
.....############.....
........######........
"#,
    },
    DistroSpec {
        id: "debian",
        display_name: "Debian",
        colors: &[
            Rgb::new(215, 10, 83),
            Rgb::new(242, 74, 128),
            Rgb::new(255, 148, 180),
        ],
        ascii: r#"
       _,met$$$$$gg.
    ,g$$$$$$$$$$$$$$$P.
  ,g$$P"        """Y$$.".
 ,$$P'              `$$$.
',$$P       ,ggs.     `$$b:
`d$$'     ,$P"'   .    $$$
 $$P      d$'     ,    $$P
 $$:      $$.   -    ,d$$'
 $$;      Y$b._   _,d$P'
 Y$$.    `.`"Y$$$$P"'
 `$$b      "-.__
  `Y$$
   `Y$$.
     `$$b.
       `Y$$b.
          `"Y$b._
              `"""
"#,
        silhouette: r#"
......##########......
....##############....
...####........####...
..###............###..
.###....######....###.
.##....###..###....##.
.##...###....##....##.
.##...##.....##...###.
.##...###...###..###..
..##...#######..###...
..###....####..###....
...###................
....####..............
.....#####............
.......#####..........
.........######.......
"#,
    },
    DistroSpec {
        id: "fedora",
        display_name: "Fedora",
        colors: &[
            Rgb::new(60, 110, 180),
            Rgb::new(81, 162, 218),
            Rgb::new(160, 215, 255),
        ],
        ascii: r#"
             .',;::::;,'.
         .';:cccccccccccc:;,.
      .;cccccccccccccccccccccc;.
    .:cccccccccccccccccccccccccc:.
  .;ccccccccccccc;.:dddl:.;ccccccc;.
 .:ccccccccccccc;OWMKOOXMWd;ccccccc:.
.:ccccccccccccc;KMMc;cc;xMMc;ccccccc:.
,cccccccccccccc;MMM.;cc;;WW:;cccccccc,
:cccccccccccccc;MMM.;cccccccccccccccc:
:ccccccc;oxOOOo;MMM0OOk.;cccccccccccc:
cccccc;0MMKxdd:;MMMkddc.;cccccccccccc;
ccccc;XM0';cccc;MMM.;cccccccccccccccc'
ccccc;MMo;ccccc;MMW.;ccccccccccccccc;
ccccc;0MNc.ccc.xMMd;ccccccccccccccc;
cccccc;dNMWXXXWM0:;cccccccccccccc:,
cccccccc;.:odl:.;cccccccccccccc:,.
:cccccccccccccccccccccccccccc:'.
.:cccccccccccccccccccccc:;,..
  '::cccccccccccccc::;,.
"#,
        silhouette: r#"
......############....
....################..
...####..........####.
..###......######..###
..##......########..##
..##......##....##..##
..##......##........##
..##....######......##
..##....######......##
..##......##........##
..##..##..##........##
..##..######........##
..###..####........###
..####............####
..##################..
..################....
"#,
    },
    DistroSpec {
        id: "nixos",
        display_name: "NixOS",
        colors: &[
            Rgb::new(82, 119, 195),
            Rgb::new(126, 186, 228),
            Rgb::new(180, 224, 255),
        ],
        ascii: r#"
          ::::.    ':::::     ::::'
          ':::::    ':::::.  ::::'
            :::::     '::::.:::::
      .......:::::..... ::::::::
     ::::::::::::::::::. ::::::    ::::.
    ::::::::::::::::::::: :::::.  .::::'
           .....           ::::' :::::'
          :::::            '::' :::::'
 ........:::::               ' :::::::::::.
'::::::::::: .               :::::........
     .::::: .::            :::::
    .::::: .::::           '''''
   .::::'  '::::: :::::::::::::::::::::
   '::::    :::::: '::::::::::::::::::
           :::::::: ''''':::::'''''''
          :::::'::::.     :::::
         .::::  ':::::'    :::::.
        .::::     :::::.    '::::
"#,
        silhouette: r#"
.....###......###.....
......###....###......
.......###..###.......
..##################..
..##################..
.....###......###.....
....###........###....
...###..........###...
..###............###..
...###..........###...
....###........###....
.....###......###.....
..##################..
..##################..
.......###..###.......
......###....###......
.....###......###.....
"#,
    },
    DistroSpec {
        id: "gentoo",
        display_name: "Gentoo",
        colors: &[
            Rgb::new(84, 72, 122),
            Rgb::new(152, 132, 220),
            Rgb::new(210, 200, 255),
        ],
        ascii: r#"
         -/oyddmdhs+:.
     -odNMMMMMMMMNNmhy+-`
   -yNMMMMMMMMMMMNNNmmdhy+-
 `omMMMMMMMMMMMMNmdmmmmddhhy/`
 omMMMMMMMMMMMNhhyyyohmdddhhhdo`
.ydMMMMMMMMMMdhs++so/smdddhhhhdm+`
 oyhdmNMMMMMMMNdyooydmddddhhhhyhNd.
  :oyhhdNNMMMMMMMNNNmmdddhhhhhyymMh
    .:+sydNMMMMMNNNmmmdddhhhhhhmMmy
       /mMMMMMMNNNmmmdddhhhhhmMNhs:
    `oNMMMMMMMNNNmmmddddhhdmMNhs+`
  `sNMMMMMMMMNNNmmmdddddmNMmhs/.
 /NMMMMMMMMNNNNmmmdddmNMNdso:`
+MMMMMMMNNNNNmmmmdmNMNdso/-
yMMNNNNNNNmmmmmNNMmhs+/-`
/hMMNNNNNNNNMNdhs++/-`
`/ohdmmddhys+++/:.`
  `-//////:--.
"#,
        silhouette: r#"
......##########......
....##############....
...################...
..##################..
..######....########..
...####......########.
....#####..##########.
......###############.
........############..
......############....
....############......
..############........
.###########..........
.#########............
..######..............
"#,
    },
    DistroSpec {
        id: "manjaro",
        display_name: "Manjaro",
        colors: &[
            Rgb::new(53, 191, 92),
            Rgb::new(98, 224, 134),
            Rgb::new(168, 245, 190),
        ],
        ascii: r#"
██████████████████  ████████
██████████████████  ████████
██████████████████  ████████
██████████████████  ████████
████████            ████████
████████  ████████  ████████
████████  ████████  ████████
████████  ████████  ████████
████████  ████████  ████████
████████  ████████  ████████
████████  ████████  ████████
████████  ████████  ████████
████████  ████████  ████████
████████  ████████  ████████
"#,
        silhouette: r#"
.############..#####.
.############..#####.
.############..#####.
.############..#####.
.#####.........#####.
.#####..#####..#####.
.#####..#####..#####.
.#####..#####..#####.
.#####..#####..#####.
.#####..#####..#####.
.#####..#####..#####.
.#####..#####..#####.
.#####..#####..#####.
.#####..#####..#####.
.#####..#####..#####.
"#,
    },
    DistroSpec {
        id: "opensuse",
        display_name: "openSUSE",
        colors: &[
            Rgb::new(115, 186, 37),
            Rgb::new(150, 216, 75),
            Rgb::new(53, 185, 171),
        ],
        ascii: r#"
           .;ldkO0000Okdl;.
       .;d00xl:^''''''^:ok00d;.
     .d00l'                'o00d.
   .d0Kd'  Okxol:;,.          :O0d.
  .OKKKK0kOKKKKKKKKKKOxo:,      lKO.
 ,0KKKKKKKKKKKKKKKK0P^,,,^dx:    ;00,
.OKKKKKKKKKKKKKKKKk'.oOPPb.'0k.   cKO.
:KKKKKKKKKKKKKKKKK: kKx..dd lKd   'OK:
dKKKKKKKKKKKOx0KKKd ^0KKKO' kKKc   dKd
dKKKKKKKKKKKK;.;oOKx,..^..;kKKK0.  dKd
:KKKKKKKKKKKK0o;...^cdxxOK0O/^^'  .0K:
 kKKKKKKKKKKKKKKK0x;,,......,;od  lKk
 '0KKKKKKKKKKKKKKKKKKKKK00KKOo^  c00'
  'kKKKOxddxkOO00000Okxoc;''   .dKk'
    l0Ko.                    .c00l'
     'l0Kk:.              .;xK0l'
        'lkK0xl:;,,,,;:ldO0kl'
            '^:ldxkkkkxdl:^'
"#,
        silhouette: r#"
......##########......
....##############....
...####........####...
..###..######....###..
.##..##########...##..
.##.######..####...##.
.##.#####....###...##.
.##.######..####...##.
.##..###########...##.
.##....#######....##..
..###............###..
...####........####...
....##############....
......##########......
"#,
    },
    DistroSpec {
        id: "alpine",
        display_name: "Alpine Linux",
        colors: &[
            Rgb::new(13, 89, 127),
            Rgb::new(66, 152, 200),
            Rgb::new(172, 224, 255),
        ],
        ascii: r#"
       .hddddddddddddddddddddddh.
      :dddddddddddddddddddddddddd:
     /dddddddddddddddddddddddddddd/
    +dddddddddddddddddddddddddddddd+
  `sdddddddddddddddddddddddddddddddds`
 `ydddddddddddd++hdddddddddddddddddddy`
.hddddddddddd+`  `+ddddh:-sdddddddddddh.
hdddddddddd+`      `+y:    .sddddddddddh
ddddddddh+`   `//`   `.`     -sddddddddd
ddddddh+`   `/hddh/`   `:s-    -sddddddd
ddddh+`   `/+/dddddh/`   `+s-    -sddddd
ddd+`   `/o` :dddddddh/`   `oy-    .yddd
hdddyo+ohddyosdddddddddho+oydddy++ohdddh
.hddddddddddddddddddddddddddddddddddddh.
 `yddddddddddddddddddddddddddddddddddy`
  `sdddddddddddddddddddddddddddddddds`
    +dddddddddddddddddddddddddddddd+
     /dddddddddddddddddddddddddddd/
      :dddddddddddddddddddddddddd:
       .hddddddddddddddddddddddh.
"#,
        silhouette: r#"
........##............
.......####...........
......######..........
.....########...##....
....##########.####...
...################...
..##################..
.####################.
######################
######################
....##############....
.....############.....
......##########......
"#,
    },
    DistroSpec {
        id: "void",
        display_name: "Void Linux",
        colors: &[
            Rgb::new(71, 128, 97),
            Rgb::new(112, 184, 144),
            Rgb::new(171, 194, 171),
        ],
        ascii: r#"
                __.;=====;.__
            _.=+==++=++=+=+===;.
             -=+++=+===+=+=+++++=_
        .     -=:``     `--==+=++==.
       _vi,    `            --+=++++:
      .uvnvi.       _._       -==+==+.
     .vvnvnI`    .;==|==;.     :|=||=|.
+QmQQmpvvnv; _yYsyQQWUUQQQm #QmQ#:QQQWUV$QQm.
 -QQWQWpvvowZ?.wQQQE==<QWWQ/QWQW.QQWW(: jQWQE
  -$QQQQmmU'  jQQQ@+=<QWQQ)mQQQ.mQQQC+;jWQQ@'
   -$WQ8Y'   WUQQQ+@=<WWQQ)mQQQ.mQQQ;+;jWQQ@'
     -``     `+QQQ@+=<QWQQ)mQQQ.mQQQ;+;jWQQ@'
      -`        `+QWQ+=<WQQ/QWQW.QQWW(;jQWQE
         `-_       ``==|==`     :|=||=|.
            `-_=,_           --+=++++:
               `--==+===++==--`
"#,
        silhouette: r#"
......##########......
....##############....
...####........####...
..###............###..
..##.....####.....##..
.##.....######.....##.
.##....########....##.
.##....########....##.
.##.....######.....##.
..##.....####.....##..
..###............###..
...####........####...
....##############....
......##########......
"#,
    },
    DistroSpec {
        id: "mint",
        display_name: "Linux Mint",
        colors: &[
            Rgb::new(135, 207, 62),
            Rgb::new(172, 232, 108),
            Rgb::new(220, 250, 185),
        ],
        ascii: r#"
             ...-:::::-...
          .-MMMMMMMMMMMMMMM-.
      .-MMMM`..-:::::::-..`MMMM-.
    .:MMMM.:MMMMMMMMMMMMMMM:.MMMM:.
   -MMM-M---MMMMMMMMMMMMMMMMMMM.MMM-
 `:MMM:MM`  :MMMM:....::-...-MMMM:MMM:`
 :MMM:MMM`  :MM:`  ``    ``  `:MMM:MMM:
.MMM.MMMM`  :MM.  -MM.  .MM-  `MMMM.MMM.
:MMM:MMMM`  :MM.  -MM.  .MM-  `MMMM-MMM:
:MMM:MMMM`  :MM.  -MM.  .MM-  `MMMM:MMM:
:MMM:MMMM`  :MM.  -MM.  .MM-  `MMMM-MMM:
.MMM.MMMM`  :MM:--:MM:--:MM:  `MMMM.MMM.
 :MMM:MMM-  `-MMMMMMMMMMMM-`  -MMM-MMM:
  :MMM:MMM:`                `:MMM:MMM:
   .MMM.MMMM:--------------:MMMM.MMM.
     '-MMMM.-MMMMMMMMMMMMMM-.MMMM-'
       '.-MMMM``--:::::--``MMMM-.'
            '-MMMMMMMMMMMMM-'
               ``-:::::-``
"#,
        silhouette: r#"
.#################....
.###################..
.###.............####.
.###..###...###...###.
.###..####.####...###.
.###..#########...###.
.###..###.#.###...###.
.###..###...###...###.
.###..###...###...###.
.###..............###.
..####...........####.
...#################..
.....##############...
"#,
    },
    DistroSpec {
        id: "pop",
        display_name: "Pop!_OS",
        colors: &[
            Rgb::new(72, 185, 199),
            Rgb::new(250, 164, 26),
            Rgb::new(150, 230, 240),
        ],
        ascii: r#"
             /////////////
         /////////////////////
      ///////*767////////////////
    //////7676767676*//////////////
   /////76767//7676767//////////////
  /////767676///*76767///////////////
 ///////767676///76767.///7676*///////
/////////767676//76767///767676////////
//////////76767676767////76767/////////
///////////76767676//////7676//////////
////////////,7676,///////767///////////
/////////////*7676///////76////////////
///////////////7676////////////////////
 ///////////////7676///767////////////
  //////////////////////'////////////
   //////.7676767676767676767,//////
    /////767676767676767676767/////
      ///////////////////////////
         /////////////////////
             /////////////
"#,
        silhouette: r#"
...#######......###...
...#########....###...
...###...###....###...
...###...###....###...
...#########....###...
...#######......###...
...###..........###...
...###..........###...
...###................
...###..........###...
......................
.####################.
.####################.
"#,
    },
    DistroSpec {
        id: "endeavouros",
        display_name: "EndeavourOS",
        colors: &[
            Rgb::new(127, 63, 191),
            Rgb::new(255, 127, 127),
            Rgb::new(127, 186, 255),
        ],
        ascii: r#"
                     ./o.
                   ./sssso-
                 `:osssssss+-
               `:+sssssssssso/.
             `-/ossssssssssssso/.
           `-/+sssssssssssssssso+:`
         `-:/+sssssssssssssssssso+/.
       `.://osssssssssssssssssssso++-
      .://+ssssssssssssssssssssssso++:
    .:///ossssssssssssssssssssssssso++:
  `:////ssssssssssssssssssssssssssso+++.
`-////+ssssssssssssssssssssssssssso++++-
 `..-+oosssssssssssssssssssssssso+++++/`
   ./++++++++++++++++++++++++++++++/:.
  `:::::::::::::::::::::::::------``
"#,
        silhouette: r#"
............##........
...........####.......
..........######......
.........########.....
........##########....
.......############...
......##############..
.....################.
....##################
...##################.
..##################..
.#################....
....###############...
..#################...
"#,
    },
    DistroSpec {
        id: "kali",
        display_name: "Kali Linux",
        colors: &[
            Rgb::new(54, 123, 240),
            Rgb::new(85, 170, 255),
            Rgb::new(175, 220, 255),
        ],
        ascii: r#"
..............
            ..,;:ccc,.
          ......''';lxO.
.....''''..........,:ld;
           .';;;:::;,,.x,
      ..'''.            0Xxoc:,.  ...
  ....                ,ONkc;,;cokOdc',.
 .                   OMo           ':ddo.
                    dMc               :OO;
                    0M.                 .:o.
                    ;Wd
                     ;XO,
                       ,d0Odlc;,..
                           ..',;:cdOOd::,.
                                    .:d;.':;.
                                       'd,  .'
                                         ;l   ..
                                          .o
                                            c
                                            .'
                                             .
"#,
        silhouette: r#"
....############......
..################....
.#####......#######...
####..........######..
###............#####..
.....####.......####..
....#######.....####..
...##########..#####..
....###############...
......############....
.........#######......
...........######.....
.............#####....
"#,
    },
    DistroSpec {
        id: "cachyos",
        display_name: "CachyOS",
        colors: &[
            Rgb::new(0, 170, 132),
            Rgb::new(0, 220, 175),
            Rgb::new(115, 255, 225),
        ],
        ascii: r#"
           .-------------------------:
          .+=========================.
         :++===++==================-       :++-
        :*++====+++++=============-        .==:
       -*+++=====+***++==========:
      =*++++========------------:
     =*+++++=====-                     ...
   .+*+++++=-===:                    .=+++=:
  :++++=====-==:                     -*****+
 :++========-=.                      .=+**+.
.+==========-.                          .
 :+++++++====-                                .--==-.
  :++==========.                             :+++++++:
   .-===========.                            =*****+*+
    .-===========:                           .+*****+:
      -=======++++:::::::::::::::::::::::::-:  .---:
       :======++++====+++******************=.
        :=====+++==========++++++++++++++*-
         .====++==============++++++++++*-
          .===+==================+++++++:
           .-=======================+++:
             ..........................
"#,
        silhouette: r#"
......############....
....################..
...######......#####..
..#####...............
.#####................
.#####................
.#####..........###...
.#####..........###...
.#####................
..#####...............
...######......#####..
....################..
......############....
"#,
    },
    DistroSpec {
        id: "bazzite",
        display_name: "Bazzite",
        colors: &[
            Rgb::new(138, 86, 255),
            Rgb::new(82, 168, 255),
            Rgb::new(220, 140, 255),
        ],
        ascii: r#"
         .:+osyyyyyso+:.
      ./syyyyyyyyyyyyyyys/.
    .+yyyyyyyyyyyyyyyyyyyyy+.
   /yyyyyyys+:-...-:oyyyyyyyy/
  +yyyyyy+.   `.-.   `+yyyyyyy+
 .yyyyyy-   .oyyyyo.   -yyyyyyy.
 /yyyyy+   `yyyyyyyy`   +yyyyyy/
 +yyyyy+   `yyyyyyyy`   +yyyyyy+
 .yyyyyy-   .oyyyyo.   -yyyyyyy.
  +yyyyyy+.   `.-.   `+yyyyyyy+
   /yyyyyyys+:-...-:oyyyyyyyy/
    .+yyyyyyyyyyyyyyyyyyyyy+.
      ./syyyyyyyyyyyyyyys/.
         .:+osyyyyyso+:.
"#,
        silhouette: r#"
......##########......
....##############....
...################...
..######......######..
.#####...####...#####.
.####...######...####.
.####...######...####.
.#####...####...#####.
..######......######..
...################...
....##############....
......##########......
"#,
    },
    DistroSpec {
        id: "linux",
        display_name: "Linux (Tux)",
        colors: &[
            Rgb::new(245, 194, 17),
            Rgb::new(235, 240, 250),
            Rgb::new(122, 162, 247),
        ],
        ascii: r#"
        #####
       #######
       ##O#O##
       #######
     ###########
    #############
   ###############
   ################
  #################
#####################
#####################
  #################
"#,
        silhouette: r#"
.......######.........
......########........
......##.##.##........
......########........
.....##########.......
....############......
...##############.....
..################....
..################....
.##################...
..################....
...#####....#####.....
..######....######....
"#,
    },
    DistroSpec {
        id: "windows",
        display_name: "Windows",
        colors: &[
            Rgb::new(0, 164, 239),
            Rgb::new(80, 210, 255),
            Rgb::new(135, 130, 255),
        ],
        ascii: r#"
██████████  ██████████
██████████  ██████████
██████████  ██████████
██████████  ██████████
██████████  ██████████

██████████  ██████████
██████████  ██████████
██████████  ██████████
██████████  ██████████
██████████  ██████████
"#,
        silhouette: r#"
.########..########.
.########..########.
.########..########.
.########..########.
.########..########.
.########..########.
....................
.########..########.
.########..########.
.########..########.
.########..########.
.########..########.
.########..########.
"#,
    },
    DistroSpec {
        id: "macos",
        display_name: "macOS",
        colors: &[
            Rgb::new(97, 187, 70),
            Rgb::new(253, 184, 39),
            Rgb::new(224, 58, 62),
            Rgb::new(150, 61, 151),
            Rgb::new(0, 157, 220),
        ],
        ascii: r#"
                    'c.
                 ,xNMM.
               .OMMMMo
               OMMM0,
     .;loddo:' loolloddol;.
   cKMMMMMMMMMMNWMMMMMMMMMM0:
 .KMMMMMMMMMMMMMMMMMMMMMMMWd.
 XMMMMMMMMMMMMMMMMMMMMMMMX.
;MMMMMMMMMMMMMMMMMMMMMMMM:
:MMMMMMMMMMMMMMMMMMMMMMMM:
.MMMMMMMMMMMMMMMMMMMMMMMMX.
 kMMMMMMMMMMMMMMMMMMMMMMMMWd.
 .XMMMMMMMMMMMMMMMMMMMMMMMMMMk
  .XMMMMMMMMMMMMMMMMMMMMMMMMK.
    kMMMMMMMMMMMMMMMMMMMMMMd
     ;KMMMMMMMWXXWMMMMMMMk.
       .cooc,.    .,coo:.
"#,
        silhouette: r#"
...........###........
..........###.........
.........##...........
....#####..#####......
..################....
.#################....
.################.....
.###############......
.################.....
.#################....
..#################...
...###############....
....#####...#####.....
"#,
    },
    DistroSpec {
        id: "rust",
        display_name: "Rust",
        colors: &[
            Rgb::new(222, 100, 48),
            Rgb::new(255, 158, 100),
            Rgb::new(255, 208, 130),
        ],
        ascii: r#"
           _~^~^~_
       \) /  o o  \ (/
         '_   -   _'
         / '-----' \
      ╭───────────────╮
      │  F E T C H Y  │
      │   R U S T     │
      ╰───────────────╯
"#,
        silhouette: r#"
........####..........
..##..########..##....
.##################...
..################....
.#####..####..#####...
.####..######..####...
.####..######..####...
.#####..####..#####...
..################....
.##################...
..##..########..##....
........####..........
"#,
    },
];

pub fn get_distro(id: &str) -> &'static DistroSpec {
    let lower = id.trim().to_ascii_lowercase();
    DISTROS
        .iter()
        .find(|d| d.id == lower)
        .unwrap_or_else(|| {
            DISTROS
                .iter()
                .find(|d| d.id == "linux")
                .expect("linux distro exists")
        })
}

pub fn distro_ids() -> Vec<&'static str> {
    DISTROS.iter().map(|d| d.id).collect()
}
