# The online server

`server.js` brings two players of the browser version together and passes their
packets on until (or unless) the two browsers reach each other directly
(WebRTC), and takes the F3 bug reports and feature requests (`reports.js`, below).
Plain Node 20+, no dependencies; nothing of the game is on it, and reports are all it
keeps. `GET /health` says how many are there.

    node server/server.js 8098          # listens on 127.0.0.1:8098

The page looks for it at `ws` next to itself (`https://HOST/umk3/ws`):

    # nginx, in the page's server block
    location = /umk3/ws {
        proxy_pass http://127.0.0.1:8098/ws;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_read_timeout 120s;
    }

    # the report board (the address is what limits reports by the hour)
    location ^~ /umk3/reports {
        proxy_pass http://127.0.0.1:8098/reports;
        proxy_set_header X-Real-IP $remote_addr;
        client_max_body_size 1m;
    }

    # /etc/systemd/system/umk3-online.service
    [Unit]
    Description=UMK3 online
    After=network.target
    [Service]
    User=sdg
    ExecStart=/usr/bin/node /home/sdg/umk3-online/server.js 8098
    Restart=always
    [Install]
    WantedBy=multi-user.target

For checks: `?net=ws://127.0.0.1:8098/ws` names another server, `&relay` keeps
the two browsers from connecting directly.

Reports are kept in `reports/` beside `server.js` (or `UMK3_REPORTS`). The board, at
`/umk3/reports/`, shows the notes, names and pictures, not the game's state and the
console's lines that come with them. On the server:

    node reports.js list                       # the open ones
    node reports.js show ID                    # one, with its state and log
    node reports.js set ID fixed "In today's build."
    node reports.js hide ID                    # off the board

How a match works (`app/src/net.rs`): both browsers run the whole game from the
same start and exchange only buttons. A frame whose other player's buttons are
not here yet runs on a guess, and is run again if the guess was wrong
(rollback). Checksums of the two games are compared every 64 frames.
`cargo run --release --example netcheck -- 20000 60 20 2` plays two machines
against each other through a line with 60 ms each way, 20 ms of jitter and 2 %
loss.
