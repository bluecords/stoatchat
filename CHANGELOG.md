# Changelog

## [0.38.3](https://github.com/bluecords/stoatchat/compare/v0.38.2...v0.38.3) (2026-12-02)


### Bug Fixes

* **push:** retry pushes lost to dropped connections; keep message text out of the log ([#136](https://github.com/bluecords/stoatchat/issues/136)) ([0e26bbd](https://github.com/bluecords/stoatchat/commit/0e26bbde9dda3430cca982a0ca22482490e4ae6c))

## [0.38.2](https://github.com/bluecords/stoatchat/compare/v0.38.1...v0.38.2) (2026-11-11)


### Bug Fixes

* **messages:** check mass-mention permission against the stored user ([#134](https://github.com/bluecords/stoatchat/issues/134)) ([790a5f3](https://github.com/bluecords/stoatchat/commit/790a5f3b67213bbb49b6bd9f0a805691b18be06f))

## [0.38.1](https://github.com/bluecords/stoatchat/compare/v0.38.0...v0.38.1) (2026-11-10)


### Bug Fixes

* **pushd:** a role mention adds a mention badge, like [@everyone](https://github.com/everyone) ([#132](https://github.com/bluecords/stoatchat/issues/132)) ([6002cc0](https://github.com/bluecords/stoatchat/commit/6002cc002091398e7de8a9360779d63c1c5acad9))

## [0.38.0](https://github.com/bluecords/stoatchat/compare/v0.37.5...v0.38.0) (2026-11-06)


### Features

* **permissions:** record who changes permissions, roles and categories ([#129](https://github.com/bluecords/stoatchat/issues/129)) ([71098e4](https://github.com/bluecords/stoatchat/commit/71098e4d694fda1d779c78f2d5d58d0b623afbd1))


### Bug Fixes

* **january:** build embeds for Amazon product links behind the captcha ([#130](https://github.com/bluecords/stoatchat/issues/130)) ([7368f75](https://github.com/bluecords/stoatchat/commit/7368f75a165a4768e94f5d6f026ef2d44b5e4741))

## [0.37.5](https://github.com/bluecords/stoatchat/compare/v0.37.4...v0.37.5) (2026-11-03)


### Bug Fixes

* **email:** put verify, reset and deletion links on their own line ([#127](https://github.com/bluecords/stoatchat/issues/127)) ([51320fa](https://github.com/bluecords/stoatchat/commit/51320fab1c62726a06a0b51a53531af048263f2b))

## [0.37.4](https://github.com/bluecords/stoatchat/compare/v0.37.3...v0.37.4) (2026-10-30)


### Bug Fixes

* **pushd:** send web push to every subscribed session, do not skip connected ones ([#125](https://github.com/bluecords/stoatchat/issues/125)) ([68bad1f](https://github.com/bluecords/stoatchat/commit/68bad1f58d85d60fd6e711a076de23f5413a9925))

## [0.37.3](https://github.com/bluecords/stoatchat/compare/v0.37.2...v0.37.3) (2026-10-24)


### Bug Fixes

* **ci:** build the voice-ingress image from this fork ([#123](https://github.com/bluecords/stoatchat/issues/123)) ([fd5c043](https://github.com/bluecords/stoatchat/commit/fd5c0438ae804fb3ca7cf0439ef6026f8597223b))

## [0.37.2](https://github.com/bluecords/stoatchat/compare/v0.37.1...v0.37.2) (2026-10-24)


### Bug Fixes

* **voice:** clear everyone still listed when a call room finishes ([#121](https://github.com/bluecords/stoatchat/issues/121)) ([6c82c22](https://github.com/bluecords/stoatchat/commit/6c82c22600c0ce6c44fd72ae78c7dd9ba9fde5b5))

## [0.37.1](https://github.com/bluecords/stoatchat/compare/v0.37.0...v0.37.1) (2026-10-24)


### Bug Fixes

* **voice:** remove the target member from the call, not the requester ([#119](https://github.com/bluecords/stoatchat/issues/119)) ([70bfff8](https://github.com/bluecords/stoatchat/commit/70bfff89857b3e98d2785da036c554fc7239715a))

## [0.37.0](https://github.com/bluecords/stoatchat/compare/v0.36.1...v0.37.0) (2026-10-23)


### Features

* **notifications:** admin notification defaults (server-wide and per channel) ([#116](https://github.com/bluecords/stoatchat/issues/116)) ([c59796a](https://github.com/bluecords/stoatchat/commit/c59796a830646ad0891506ea6eda393a83d66781))

## [0.36.1](https://github.com/bluecords/stoatchat/compare/v0.36.0...v0.36.1) (2026-10-23)


### Bug Fixes

* **pushd:** [@everyone](https://github.com/everyone) only reaches people who can see the channel ([#114](https://github.com/bluecords/stoatchat/issues/114)) ([4104580](https://github.com/bluecords/stoatchat/commit/4104580a20eefe0222805cbec977865bd87e6dfd))

## [0.36.0](https://github.com/bluecords/stoatchat/compare/v0.35.0...v0.36.0) (2026-10-23)


### Features

* **push:** phone alerts follow a category's notification level and mute ([#112](https://github.com/bluecords/stoatchat/issues/112)) ([e539a0b](https://github.com/bluecords/stoatchat/commit/e539a0bf5a525c94bbba8a25fc2cbd12a2676dd8))

## [0.35.0](https://github.com/bluecords/stoatchat/compare/v0.34.1...v0.35.0) (2026-10-22)


### Features

* **categories:** categories carry permissions that their channels inherit ([#110](https://github.com/bluecords/stoatchat/issues/110)) ([351b8b2](https://github.com/bluecords/stoatchat/commit/351b8b2f70edf157c66a30a22242e915d4d696ee))

## [0.34.1](https://github.com/bluecords/stoatchat/compare/v0.34.0...v0.34.1) (2026-10-16)


### Bug Fixes

* **embeds:** retry Facebook/Instagram preview fetches that come back empty ([#107](https://github.com/bluecords/stoatchat/issues/107)) ([c0ee5aa](https://github.com/bluecords/stoatchat/commit/c0ee5aaa0ac5557276ce0d66fc1ad042a719426c))

## [0.34.0](https://github.com/bluecords/stoatchat/compare/v0.33.0...v0.34.0) (2026-10-11)


### Features

* **servers:** last_seen on the admin member-attribution route ([#105](https://github.com/bluecords/stoatchat/issues/105)) ([0390559](https://github.com/bluecords/stoatchat/commit/0390559610ab1bd122ed72e0b75d5a02c5cb72b4))

## [0.33.0](https://github.com/bluecords/stoatchat/compare/v0.32.1...v0.33.0) (2026-10-10)


### Features

* **delta:** finish a Discord claim's migration natively on Confirm ([#102](https://github.com/bluecords/stoatchat/issues/102)) ([3dcb8c9](https://github.com/bluecords/stoatchat/commit/3dcb8c9252dd7259d8d5d19033a802f2751272f2))
* **push:** members who chose "All Messages" for a channel also get a push for it ([#103](https://github.com/bluecords/stoatchat/issues/103)) ([e6d959c](https://github.com/bluecords/stoatchat/commit/e6d959c1df553934bf43256aa345bfea3dc478c0))

## [0.32.1](https://github.com/bluecords/stoatchat/compare/v0.32.0...v0.32.1) (2026-10-08)


### Bug Fixes

* **pushd:** friend-request web push links to the Friends page ([#100](https://github.com/bluecords/stoatchat/issues/100)) ([f637bb9](https://github.com/bluecords/stoatchat/commit/f637bb9c544b1aa220db812886c8316c4b57319f))

## [0.32.0](https://github.com/bluecords/stoatchat/compare/v0.31.0...v0.32.0) (2026-10-03)


### Features

* **pushd:** log every push decision (skipped, queued, accepted) ([#96](https://github.com/bluecords/stoatchat/issues/96)) ([d23bea6](https://github.com/bluecords/stoatchat/commit/d23bea664adaf9fb5738720da5253e95d2422689))

## [0.31.0](https://github.com/bluecords/stoatchat/compare/v0.30.1...v0.31.0) (2026-10-01)


### Features

* move a message, or a whole forum post with its replies, to another channel ([#94](https://github.com/bluecords/stoatchat/issues/94)) ([4633ede](https://github.com/bluecords/stoatchat/commit/4633ede17d3557dc9f9be5eb39f8c1f4ef27f39e))

## [0.30.1](https://github.com/bluecords/stoatchat/compare/v0.30.0...v0.30.1) (2026-09-26)


### Bug Fixes

* **bonfire:** stop debug-build stack overflow on Windows on first connection ([#92](https://github.com/bluecords/stoatchat/issues/92)) ([ace9752](https://github.com/bluecords/stoatchat/commit/ace9752823e3e95bba1d7a287204e3152379c008))

## [0.30.0](https://github.com/bluecords/stoatchat/compare/v0.29.1...v0.30.0) (2026-09-25)


### Features

* **embeds:** keep our own copy of link-preview images ([#89](https://github.com/bluecords/stoatchat/issues/89)) ([041fb18](https://github.com/bluecords/stoatchat/commit/041fb1815fd915b78f81f94f11b587ab90c9138e))

## [0.29.1](https://github.com/bluecords/stoatchat/compare/v0.29.0...v0.29.1) (2026-09-25)


### Bug Fixes

* **bonfire:** server heartbeat so quiet background tabs stop reconnecting ([#87](https://github.com/bluecords/stoatchat/issues/87)) ([3ec636a](https://github.com/bluecords/stoatchat/commit/3ec636a01097531c7ee07d4a372752f29b5e5ab9))

## [0.29.0](https://github.com/bluecords/stoatchat/compare/v0.28.1...v0.29.0) (2026-09-25)


### Features

* **forum:** per-forum gallery_layout setting (list vs two-column gallery) ([#85](https://github.com/bluecords/stoatchat/issues/85)) ([7c27cf1](https://github.com/bluecords/stoatchat/commit/7c27cf168cf1a29fe225a4fabe1d513190b44dbb))

## [0.28.1](https://github.com/bluecords/stoatchat/compare/v0.28.0...v0.28.1) (2026-09-25)


### Bug Fixes

* **pushd:** send web push with Urgency: high ([#83](https://github.com/bluecords/stoatchat/issues/83)) ([e48351b](https://github.com/bluecords/stoatchat/commit/e48351bf3e8ae735edfee2752d1d1d528c4073e9))

## [0.28.0](https://github.com/bluecords/stoatchat/compare/v0.27.0...v0.28.0) (2026-09-24)


### Features

* **push:** decide push per device, not per user ([#80](https://github.com/bluecords/stoatchat/issues/80)) ([5b9e77a](https://github.com/bluecords/stoatchat/commit/5b9e77a38d68fb33c961ea12441e89432156d914))

## [0.27.0](https://github.com/bluecords/stoatchat/compare/v0.26.0...v0.27.0) (2026-09-19)


### Features

* **messages:** let an author add uploaded files to a message when editing it ([#78](https://github.com/bluecords/stoatchat/issues/78)) ([2ff25e8](https://github.com/bluecords/stoatchat/commit/2ff25e81b4572f6c8bf680f732a3e94805b7a955))

## [0.26.0](https://github.com/bluecords/stoatchat/compare/v0.25.0...v0.26.0) (2026-09-19)


### Features

* **permissions:** add VerifyMembers so moderators can verify members without ManageServer ([#76](https://github.com/bluecords/stoatchat/issues/76)) ([1f2ba8a](https://github.com/bluecords/stoatchat/commit/1f2ba8a80482b729ea1bb3bf4e5902e3cfe3b3d4))

## [0.25.0](https://github.com/bluecords/stoatchat/compare/v0.24.5...v0.25.0) (2026-09-13)


### Features

* **permissions:** add UseAnimatedEmoji permission bit (40) ([45cdaca](https://github.com/bluecords/stoatchat/commit/45cdaca297856e737c7a3587130b32dd2b89b027))


### Bug Fixes

* **pushd:** strip emoji-pack PUA marker from notification body ([#75](https://github.com/bluecords/stoatchat/issues/75)) ([6fb2350](https://github.com/bluecords/stoatchat/commit/6fb2350266b80e328126803be98fb5eb1ccc103d))

## [0.24.5](https://github.com/bluecords/stoatchat/compare/v0.24.4...v0.24.5) (2026-09-13)


### Bug Fixes

* **pushd:** stop mass-mention/role-mention push from failing outright ([#71](https://github.com/bluecords/stoatchat/issues/71)) ([114208a](https://github.com/bluecords/stoatchat/commit/114208af3002b47109968a4ef6a689ce9e8813fb))

## [0.24.4](https://github.com/bluecords/stoatchat/compare/v0.24.3...v0.24.4) (2026-09-13)


### Bug Fixes

* **ratelimit:** member management gets its own bucket ([#69](https://github.com/bluecords/stoatchat/issues/69)) ([ea86e40](https://github.com/bluecords/stoatchat/commit/ea86e40004ab529e17db5c135f39ea2d985b5857))

## [0.24.3](https://github.com/bluecords/stoatchat/compare/v0.24.2...v0.24.3) (2026-09-12)


### Bug Fixes

* **compose:** minio/mc moved off Docker Hub to quay.io ([b7fb725](https://github.com/bluecords/stoatchat/commit/b7fb725f73b82856102bad52c6e7c581349ab367))
* **safety:** name the people and link the message in report announcements ([#68](https://github.com/bluecords/stoatchat/issues/68)) ([a214dbb](https://github.com/bluecords/stoatchat/commit/a214dbbd258c2549f3efde60fa8ebdf194a08859))

## [0.24.2](https://github.com/bluecords/stoatchat/compare/v0.24.1...v0.24.2) (2026-09-08)


### Bug Fixes

* **ratelimit:** confirming Discord claims is bulk work, not a server edit ([#65](https://github.com/bluecords/stoatchat/issues/65)) ([3903c18](https://github.com/bluecords/stoatchat/commit/3903c18005374145b825bcc29d0499079f9d4593))

## [0.24.1](https://github.com/bluecords/stoatchat/compare/v0.24.0...v0.24.1) (2026-09-07)


### Bug Fixes

* **consent:** a new account must not be born already consented ([#63](https://github.com/bluecords/stoatchat/issues/63)) ([56d8be4](https://github.com/bluecords/stoatchat/commit/56d8be416b1fd283dd2bff2c114dc780c5869c1b))

## [0.24.0](https://github.com/bluecords/stoatchat/compare/v0.23.2...v0.24.0) (2026-09-07)


### Features

* **policy:** let a member claim their Discord identity from the consent gate ([#61](https://github.com/bluecords/stoatchat/issues/61)) ([30427a3](https://github.com/bluecords/stoatchat/commit/30427a3a9955957b5d4bab79427b8342234491e7))

## [0.23.2](https://github.com/bluecords/stoatchat/compare/v0.23.1...v0.23.2) (2026-09-06)


### Bug Fixes

* **pushd:** prune FCM tokens the server reports as UNREGISTERED ([#58](https://github.com/bluecords/stoatchat/issues/58)) ([5c24d18](https://github.com/bluecords/stoatchat/commit/5c24d189069a7bf6d0c2a0cf883f69e06f3422f6))
* **push:** show the author's display name, honour masquerade, drop "Revolt" ([#60](https://github.com/bluecords/stoatchat/issues/60)) ([cb0ddc9](https://github.com/bluecords/stoatchat/commit/cb0ddc93100ed4b8cd3f683a9b858307518a42d6))

## [0.23.1](https://github.com/bluecords/stoatchat/compare/v0.23.0...v0.23.1) (2026-09-06)


### Bug Fixes

* **invites:** the attribution route collided with member fetch and 404'd ([#56](https://github.com/bluecords/stoatchat/issues/56)) ([21e9d25](https://github.com/bluecords/stoatchat/commit/21e9d2556fac31bf4d5f32b419c2d3131cfabe3c))

## [0.23.0](https://github.com/bluecords/stoatchat/compare/v0.22.0...v0.23.0) (2026-09-06)


### Features

* **invites:** record who invited a member, and let a code carry a limit ([#54](https://github.com/bluecords/stoatchat/issues/54)) ([4d1b616](https://github.com/bluecords/stoatchat/commit/4d1b61681ab40952dc71ddb416088ef067fd6929))

## [0.22.0](https://github.com/bluecords/stoatchat/compare/v0.21.0...v0.22.0) (2026-09-03)


### Features

* **safety:** announce new reports in a moderation channel ([#50](https://github.com/bluecords/stoatchat/issues/50)) ([e4bd92f](https://github.com/bluecords/stoatchat/commit/e4bd92ff3e52f7d72ab55c84bf85cdfaa4a4bfdc))


### Bug Fixes

* **servers:** member search missed everyone whose name was capitalised ([#51](https://github.com/bluecords/stoatchat/issues/51)) ([9761662](https://github.com/bluecords/stoatchat/commit/9761662a211354e4023392d5197020e21b92db9e))

## [0.21.0](https://github.com/bluecords/stoatchat/compare/v0.20.1...v0.21.0) (2026-08-31)


### Features

* **consent:** the consent gate - storage, routes, and flagged-off enforcement ([#48](https://github.com/bluecords/stoatchat/issues/48)) ([d5ecb55](https://github.com/bluecords/stoatchat/commit/d5ecb55200b9f809de206aa9d0cd1f409fe1e569))

## [0.20.1](https://github.com/bluecords/stoatchat/compare/v0.20.0...v0.20.1) (2026-08-29)


### Bug Fixes

* **pushd:** send web push as aes128gcm, and stop pruning on our own bad requests ([#46](https://github.com/bluecords/stoatchat/issues/46)) ([09ca8ed](https://github.com/bluecords/stoatchat/commit/09ca8eda25586c8de1027748447d74aef9107c2a))

## [0.20.0](https://github.com/bluecords/stoatchat/compare/v0.19.3...v0.20.0) (2026-08-24)


### Features

* actually erase accounts when their deletion falls due ([#43](https://github.com/bluecords/stoatchat/issues/43)) ([8fb8524](https://github.com/bluecords/stoatchat/commit/8fb852473704b9c8ed2cf970df9fa191cc4fb14f))

## [0.19.3](https://github.com/bluecords/stoatchat/compare/v0.19.2...v0.19.3) (2026-08-24)


### Bug Fixes

* sending a message outside a server 500s ([#42](https://github.com/bluecords/stoatchat/issues/42)) ([e65905d](https://github.com/bluecords/stoatchat/commit/e65905d632ef1575368cfb3dcc761aeb44ae5952))

## [0.19.2](https://github.com/bluecords/stoatchat/compare/v0.19.1...v0.19.2) (2026-08-22)


### Bug Fixes

* privileged users were getting the LOWEST message length cap ([#40](https://github.com/bluecords/stoatchat/issues/40)) ([9c3cff7](https://github.com/bluecords/stoatchat/commit/9c3cff7c78f8fd7269bb03b3f546bfaaf21690f5))

## [0.19.1](https://github.com/bluecords/stoatchat/compare/v0.19.0...v0.19.1) (2026-08-15)


### Bug Fixes

* link the suspension email to NAC's own community guidelines ([#38](https://github.com/bluecords/stoatchat/issues/38)) ([08e5e88](https://github.com/bluecords/stoatchat/commit/08e5e887e177f7a73f25d2c0fb3fca60983c7532))

## [0.19.0](https://github.com/bluecords/stoatchat/compare/v0.18.0...v0.19.0) (2026-08-15)


### Features

* send NAC's own email copy, not Stoat/Revolt branding ([#36](https://github.com/bluecords/stoatchat/issues/36)) ([7608525](https://github.com/bluecords/stoatchat/commit/76085255e67efd91d3c4d34e3df6b1121a03033b))

## [0.18.0](https://github.com/bluecords/stoatchat/compare/v0.17.3...v0.18.0) (2026-08-07)


### Features

* record who invited a new member, and land joins in a holding role ([#33](https://github.com/bluecords/stoatchat/issues/33)) ([777e1a7](https://github.com/bluecords/stoatchat/commit/777e1a7647945c650844bfc6aeb0799767a37030))


### Bug Fixes

* complete default_member_role rollout to test helpers, and allow manual Rust CI runs ([#35](https://github.com/bluecords/stoatchat/issues/35)) ([d914b82](https://github.com/bluecords/stoatchat/commit/d914b827a148ea4b2f75146b2c0c6d551569d7b5))

## [0.17.3](https://github.com/bluecords/stoatchat/compare/v0.17.2...v0.17.3) (2026-07-15)


### Bug Fixes

* retry AMQP connect at startup instead of panicking ([#30](https://github.com/bluecords/stoatchat/issues/30)) ([352379e](https://github.com/bluecords/stoatchat/commit/352379e564854f7b998bb548853c6c8793a63ed5))

## [0.17.2](https://github.com/bluecords/stoatchat/compare/v0.17.1...v0.17.2) (2026-07-13)


### Bug Fixes

* reconnect crond/pushd AMQP consumers after broker restart ([#26](https://github.com/bluecords/stoatchat/issues/26)) ([f01822a](https://github.com/bluecords/stoatchat/commit/f01822a9d40a66fda0465d111f1e942a5d637b5e))

## [0.17.1](https://github.com/bluecords/stoatchat/compare/v0.17.0...v0.17.1) (2026-07-08)


### Bug Fixes

* recover AMQP connection after RabbitMQ broker restart ([#22](https://github.com/bluecords/stoatchat/issues/22)) ([0055823](https://github.com/bluecords/stoatchat/commit/0055823f6faa4e62bb39683134a405d0709c78d0))

## [0.17.0](https://github.com/bluecords/stoatchat/compare/v0.16.0...v0.17.0) (2026-07-04)


### Features

* add server-to-server sponsor role grant/revoke endpoint ([#19](https://github.com/bluecords/stoatchat/issues/19)) ([b5e49f6](https://github.com/bluecords/stoatchat/commit/b5e49f64cb706cc2b2e27ddbe4b7781fbdb9ea8a))

## [0.16.0](https://github.com/bluecords/stoatchat/compare/v0.15.1...v0.16.0) (2026-07-01)


### Features

* accept forum_tags when editing a forum post ([#16](https://github.com/bluecords/stoatchat/issues/16)) ([414e0fd](https://github.com/bluecords/stoatchat/commit/414e0fda3a403e5ed1e91c4b8e9ab673b7e86c90))

## [0.15.1](https://github.com/bluecords/stoatchat/compare/v0.15.0...v0.15.1) (2026-07-01)


### Bug Fixes

* apply allowed_tags/solution_enabled on forum channel edits ([#13](https://github.com/bluecords/stoatchat/issues/13)) ([071b002](https://github.com/bluecords/stoatchat/commit/071b002daaf50c3c8c91fdb1d4b1294f9fd4c78c))

## [0.15.0](https://github.com/bluecords/stoatchat/compare/v0.14.0...v0.15.0) (2026-06-30)


### Features

* add ForumChannel type with solution marking ([b3fbd9c](https://github.com/bluecords/stoatchat/commit/b3fbd9c494b2066e85cc53a00d830f4d047cd471))

## [0.14.0](https://github.com/bluecords/stoatchat/compare/v0.13.7...v0.14.0) (2026-06-29)


### Features

* role classes (Admin/Member/Free) + instance-level min client version gate ([b79d40c](https://github.com/bluecords/stoatchat/commit/b79d40c97a2d6581b3b5fd6032943573e99b1198))


### Bug Fixes

* allow true server owner to bypass rank check on channel role-permission overrides ([c18bfa8](https://github.com/bluecords/stoatchat/commit/c18bfa8016954a1c439a07d82b2d2ccd83ddafa2))
* point docs favicon to correct location ([#789](https://github.com/bluecords/stoatchat/issues/789)) ([bebfe34](https://github.com/bluecords/stoatchat/commit/bebfe349227d8cc555e1b488eb343f2c28b28b88))
* saving role permissions for privileged/admin users ([#3](https://github.com/bluecords/stoatchat/issues/3)) ([4a4af7d](https://github.com/bluecords/stoatchat/commit/4a4af7de82e21cf40c5c8be4b7df7f628fea42b2))
* **voice:** raise LiveKit join-token TTL 10s -&gt; 30s for mobile ([484e05f](https://github.com/bluecords/stoatchat/commit/484e05f0b8c36a5a28ae118f92c49c35e43ec316))
* **voice:** raise LiveKit join-token TTL 30s -&gt; 300s, 30s still too short ([#2](https://github.com/bluecords/stoatchat/issues/2)) ([9c3a871](https://github.com/bluecords/stoatchat/commit/9c3a8719243ea1c3e26a8d48de55c0e5ee7ac605))

## [0.13.7](https://github.com/stoatchat/stoatchat/compare/v0.13.6...v0.13.7) (2026-05-21)


### Bug Fixes

* sanitize emoji input to handle variation selectors ([#774](https://github.com/stoatchat/stoatchat/issues/774)) ([2d308e0](https://github.com/stoatchat/stoatchat/commit/2d308e03d58c19f27b5b4d65dc2a15ef20b56190))
* update mention count badge for channel acks ([#769](https://github.com/stoatchat/stoatchat/issues/769)) ([0d9ae50](https://github.com/stoatchat/stoatchat/commit/0d9ae508d9d2199f0e408b8ca634d20489be6f61))

## [0.13.6](https://github.com/stoatchat/stoatchat/compare/v0.13.5...v0.13.6) (2026-05-18)


### Features

* Update FCM payload for android notifications ([#766](https://github.com/stoatchat/stoatchat/issues/766)) ([acbc087](https://github.com/stoatchat/stoatchat/commit/acbc087982e9aeb05cabc5ab4c9b1291f67490ad))
* user slowmode events ([#760](https://github.com/stoatchat/stoatchat/issues/760)) ([af0d8aa](https://github.com/stoatchat/stoatchat/commit/af0d8aad14dc68d88159d0e1c714077d362e21e4))


### Bug Fixes

* include `minio` region as tests need it ([#761](https://github.com/stoatchat/stoatchat/issues/761)) ([298742d](https://github.com/stoatchat/stoatchat/commit/298742dbad4eafae356f976c56b9db23904b0c3a))
* set env var for publishing crates ([#768](https://github.com/stoatchat/stoatchat/issues/768)) ([018afaf](https://github.com/stoatchat/stoatchat/commit/018afaf38f6330d92dad2a68b640c0cb3f6b639a))
* Use proper headers to determine IP when not behind cloudflare ([#764](https://github.com/stoatchat/stoatchat/issues/764)) ([494c8b7](https://github.com/stoatchat/stoatchat/commit/494c8b7cabaae2a51039a7a5b559d5e2e5279554))
* voice ingress crashing due to new Result in AMQP::new_auto() ([#765](https://github.com/stoatchat/stoatchat/issues/765)) ([2871632](https://github.com/stoatchat/stoatchat/commit/2871632382395cb20cbe0047c542d3ac31ff3f03))


### Miscellaneous Chores

* switch to lapin ([#767](https://github.com/stoatchat/stoatchat/issues/767)) ([5b19853](https://github.com/stoatchat/stoatchat/commit/5b1985381ae829a92c80a19e91a414cd9dc4de93))

## [0.13.5](https://github.com/stoatchat/stoatchat/compare/v0.13.4...v0.13.5) (2026-05-17)


### Bug Fixes

* dont panic on hash missing when deleting files ([#755](https://github.com/stoatchat/stoatchat/issues/755)) ([c902077](https://github.com/stoatchat/stoatchat/commit/c902077cf51076fee11712eb732dc8a8f786fc4b))

## [0.13.4](https://github.com/stoatchat/stoatchat/compare/v0.13.3...v0.13.4) (2026-05-16)


### Bug Fixes

* add TLS feature to livekit-api crate ([#753](https://github.com/stoatchat/stoatchat/issues/753)) ([6cfee1f](https://github.com/stoatchat/stoatchat/commit/6cfee1f601c1e084df7c8f1e7a5e8a560d1dd514))

## [0.13.3](https://github.com/stoatchat/stoatchat/compare/v0.13.2...v0.13.3) (2026-05-15)


### Bug Fixes

* don't automatically set up rabbitmq in delta ([#749](https://github.com/stoatchat/stoatchat/issues/749)) ([7647cfc](https://github.com/stoatchat/stoatchat/commit/7647cfc8d93aba99f5faef13eb3d970097540d76))
* don't declare queues which seem to cause the backend to crash in prod ([7647cfc](https://github.com/stoatchat/stoatchat/commit/7647cfc8d93aba99f5faef13eb3d970097540d76))

## [0.13.2](https://github.com/stoatchat/stoatchat/compare/v0.13.1...v0.13.2) (2026-05-11)


### Bug Fixes

* update default exchange to `revolt.default` ([#746](https://github.com/stoatchat/stoatchat/issues/746)) ([fcb8091](https://github.com/stoatchat/stoatchat/commit/fcb8091cd7a00d7f26c798daa33aae4b923b2a8b))

## [0.13.1](https://github.com/stoatchat/stoatchat/compare/v0.13.0...v0.13.1) (2026-05-10)


### Bug Fixes

* amqprs startup bug ([#744](https://github.com/stoatchat/stoatchat/issues/744)) ([1100eaf](https://github.com/stoatchat/stoatchat/commit/1100eaf46f849f2509ae01ac497556ca33bde778))

## [0.13.0](https://github.com/stoatchat/stoatchat/compare/v0.12.1...v0.13.0) (2026-05-08)


### Features

* add embed support for YouTube Shorts ([#734](https://github.com/stoatchat/stoatchat/issues/734)) ([d46c7f7](https://github.com/stoatchat/stoatchat/commit/d46c7f7f3c04524c0639c3e0a122626f8e0b3bf7))
* add emoji rename endpoint ([#714](https://github.com/stoatchat/stoatchat/issues/714)) ([23ad135](https://github.com/stoatchat/stoatchat/commit/23ad1359834bb7d07a460b8678d6a6ebffc73eb0))
* add legal links to root payload ([#733](https://github.com/stoatchat/stoatchat/issues/733)) ([21d8201](https://github.com/stoatchat/stoatchat/commit/21d82018cf84ab0fdd10613d254b9562aea8eea3))
* add role icon support ([#724](https://github.com/stoatchat/stoatchat/issues/724)) ([841985d](https://github.com/stoatchat/stoatchat/commit/841985d3b994df1c6eefab2fc7ecbd77ab22c493))
* Add webhook endpoints for editing and deleting messages ([#682](https://github.com/stoatchat/stoatchat/issues/682)) ([6f3441c](https://github.com/stoatchat/stoatchat/commit/6f3441cf4acac2a8e6e1bf07a279a153b80f7956))
* automatically sanitise usernames on create/update ([#689](https://github.com/stoatchat/stoatchat/issues/689)) ([e937697](https://github.com/stoatchat/stoatchat/commit/e93769786c7669485a659ee471630740d3cea702))
* blacklist private ip ranges and add january domain blocklist ([#731](https://github.com/stoatchat/stoatchat/issues/731)) ([6b41db9](https://github.com/stoatchat/stoatchat/commit/6b41db984bb491b2e58324309cc70d8c14e0b814))
* Rewrite acks ([#741](https://github.com/stoatchat/stoatchat/issues/741)) ([ab5bd47](https://github.com/stoatchat/stoatchat/commit/ab5bd47a39ee889de0b5ae6e7b560620853daead))


### Bug Fixes

* add new_user_hours to configuration limits ([#729](https://github.com/stoatchat/stoatchat/issues/729)) ([279f5d5](https://github.com/stoatchat/stoatchat/commit/279f5d5fd7af2df55902c706859ec07f569cdb1e))
* add reconnection policy to Redis subscriber to prevent ghost state ([#708](https://github.com/stoatchat/stoatchat/issues/708)) ([057f2bb](https://github.com/stoatchat/stoatchat/commit/057f2bb8b359f8b942741a30ff54eeb8fbe3e0b1))
* docker compose file had personal url in it ([#742](https://github.com/stoatchat/stoatchat/issues/742)) ([0719985](https://github.com/stoatchat/stoatchat/commit/0719985ac5636590f91e6f9ec4b68f3eded70c13))
* don't strip ICC from exif ([#735](https://github.com/stoatchat/stoatchat/issues/735)) ([d76a711](https://github.com/stoatchat/stoatchat/commit/d76a71141f3e508f6308ba52fa28eaeb56fb3438))
* dont send notification in fcm ([#721](https://github.com/stoatchat/stoatchat/issues/721)) ([89171e9](https://github.com/stoatchat/stoatchat/commit/89171e9bd0f15711157e78c6eec0fe7b480de93a))
* encode filenames in redirects ([#737](https://github.com/stoatchat/stoatchat/issues/737)) ([9fd7128](https://github.com/stoatchat/stoatchat/commit/9fd7128f800badbd184baf943d4f799e601201e4))
* january ip redirects & domain resolver ([#738](https://github.com/stoatchat/stoatchat/issues/738)) ([356491e](https://github.com/stoatchat/stoatchat/commit/356491e934b274f9e895df883dd63ef0b3123510))
* update message length validation to remove upper limit ([#723](https://github.com/stoatchat/stoatchat/issues/723)) ([ed4fd5e](https://github.com/stoatchat/stoatchat/commit/ed4fd5ebfe6d0ea534a0898da4afdc1f4e2cd6c5))
* use correct response for NoEffect errors ([#732](https://github.com/stoatchat/stoatchat/issues/732)) ([5378cd2](https://github.com/stoatchat/stoatchat/commit/5378cd22b4c7d85f44c31a6af0dda00941b80d5c))

## [0.12.1](https://github.com/stoatchat/stoatchat/compare/v0.12.0...v0.12.1) (2026-04-10)


### Bug Fixes

* add migration to update existing files to be animated ([#705](https://github.com/stoatchat/stoatchat/issues/705)) ([f2c056a](https://github.com/stoatchat/stoatchat/commit/f2c056a1515be493b195f3f5db5886c2ddf36700))
* don't send self dm notifications ([#706](https://github.com/stoatchat/stoatchat/issues/706)) ([f30b729](https://github.com/stoatchat/stoatchat/commit/f30b729ca90d0be6853c57ab4935694e5e59ae56))
* mise start + missing docker image ([#564](https://github.com/stoatchat/stoatchat/issues/564)) ([fb8fe16](https://github.com/stoatchat/stoatchat/commit/fb8fe1655776791421284a6a093e86f0320c258a))
* test failure due to wrong assertion ([#707](https://github.com/stoatchat/stoatchat/issues/707)) ([f81e329](https://github.com/stoatchat/stoatchat/commit/f81e3291bdd57af9ceedb2987b111acc7051d69c))

## [0.12.0](https://github.com/stoatchat/stoatchat/compare/v0.11.5...v0.12.0) (2026-03-28)


### Features

* add bug report template for issue tracking ([#627](https://github.com/stoatchat/stoatchat/issues/627)) ([f777e28](https://github.com/stoatchat/stoatchat/commit/f777e2863c6ca50057c8b5d0a5be14915d287724))
* Add slowmode functionality to text channels ([#680](https://github.com/stoatchat/stoatchat/issues/680)) ([6107f24](https://github.com/stoatchat/stoatchat/commit/6107f242fd3ebaff71a15f9a16330ffbcb4f2d7b))
* Allow restricting server creation to specific users ([#685](https://github.com/stoatchat/stoatchat/issues/685)) ([edfa97d](https://github.com/stoatchat/stoatchat/commit/edfa97db108c9c81828547f98a1db5315cb5ba4a))
* compute thumbhash for images ([#596](https://github.com/stoatchat/stoatchat/issues/596)) ([c2d4369](https://github.com/stoatchat/stoatchat/commit/c2d4369e160f32d79bce0a0b0f14677f89de3669))
* Detect animation in image files for fetch_preview ([#574](https://github.com/stoatchat/stoatchat/issues/574)) ([3fa0abf](https://github.com/stoatchat/stoatchat/commit/3fa0abf47f5f42ddd8ee041fe4c44fbc5ba800c1))
* expose global and user limits in root API response ([#644](https://github.com/stoatchat/stoatchat/issues/644)) ([0b522eb](https://github.com/stoatchat/stoatchat/commit/0b522ebddc17f2e3f792ff5e2347793e9849fa23))
* implement time based message sweep on user ban ([#670](https://github.com/stoatchat/stoatchat/issues/670)) ([98c7b1b](https://github.com/stoatchat/stoatchat/commit/98c7b1b5a5b9fdac5c0ab83be10f0e23114dbfc9))
* load config from env vars ([#576](https://github.com/stoatchat/stoatchat/issues/576)) ([5191bd1](https://github.com/stoatchat/stoatchat/commit/5191bd16b2a905b8409838e34eb0baca96f08580))
* parse message push notification content and replace internal formatting ([#693](https://github.com/stoatchat/stoatchat/issues/693)) ([d1e72ce](https://github.com/stoatchat/stoatchat/commit/d1e72cee42c54e16f4e49af569897528b10a28ca))
* Transfer ownership ([#396](https://github.com/stoatchat/stoatchat/issues/396)) ([735d644](https://github.com/stoatchat/stoatchat/commit/735d644e043793cb86e74aab5b88bb4b8bc17ba2))
* update livekit ([#698](https://github.com/stoatchat/stoatchat/issues/698)) ([f181edc](https://github.com/stoatchat/stoatchat/commit/f181edc8f2ff3ce4b6d48938dfc73931ecfa2279))


### Bug Fixes

* add flag for disabling events instead of commenting them out ([#695](https://github.com/stoatchat/stoatchat/issues/695)) ([a5cd08a](https://github.com/stoatchat/stoatchat/commit/a5cd08a655dece4269f3ac84fa2387ae356709a5))
* add masquerade permission to default direct message settings ([#665](https://github.com/stoatchat/stoatchat/issues/665)) ([ab52569](https://github.com/stoatchat/stoatchat/commit/ab525699bd6663333f0e9fed6d2455e482e6a09f))
* Check for appropriate permission for removing other users avatar ([#657](https://github.com/stoatchat/stoatchat/issues/657)) ([d56135e](https://github.com/stoatchat/stoatchat/commit/d56135e0cbc713884c9378832952f7ad490fa315))
* default video resolution is a non-existent size ([#601](https://github.com/stoatchat/stoatchat/issues/601)) ([0698e11](https://github.com/stoatchat/stoatchat/commit/0698e115e8d003d615e468c4fb9654e6bbc9107f)), closes [#588](https://github.com/stoatchat/stoatchat/issues/588)
* **docs:** Update GitHub links ([#647](https://github.com/stoatchat/stoatchat/issues/647)) ([b830631](https://github.com/stoatchat/stoatchat/commit/b830631bd25a546844b7bdd30386084bb365e4de))
* don't use a bitop for OR ([#676](https://github.com/stoatchat/stoatchat/issues/676)) ([5701b5c](https://github.com/stoatchat/stoatchat/commit/5701b5c18c513f796af365169ceaea372a22638c))
* Fix typo for p256dh in vapid notification flow ([#622](https://github.com/stoatchat/stoatchat/issues/622)) ([a80ad1c](https://github.com/stoatchat/stoatchat/commit/a80ad1cbe58b8af5e45751e51d94d93c1cea1c9f))
* improve generated openapi.json ([#584](https://github.com/stoatchat/stoatchat/issues/584)) ([52ed510](https://github.com/stoatchat/stoatchat/commit/52ed5100c2446e0b261085639e123e7e124cab2c))
* no node state set on channel creation ([#653](https://github.com/stoatchat/stoatchat/issues/653)) ([24d0d2b](https://github.com/stoatchat/stoatchat/commit/24d0d2b7266f6f8a692d0a52704acfecf517674c))
* only show first line on commit messages ([#696](https://github.com/stoatchat/stoatchat/issues/696)) ([91783b9](https://github.com/stoatchat/stoatchat/commit/91783b906697fc85305dee683f7c15dda55f0c50))
* pass &str to Reference ([#697](https://github.com/stoatchat/stoatchat/issues/697)) ([ccda6f5](https://github.com/stoatchat/stoatchat/commit/ccda6f5c53ee043705f7ff6b5f6c393f020781de))
* redis_url vs redis_uri in config ([#666](https://github.com/stoatchat/stoatchat/issues/666)) ([b0b728f](https://github.com/stoatchat/stoatchat/commit/b0b728fb0dbc9ee28360301de1c3ea501bbbff1d))
* replace some links and Revolt mentions to current Stoat ([#515](https://github.com/stoatchat/stoatchat/issues/515)) ([d629e89](https://github.com/stoatchat/stoatchat/commit/d629e89304be2f0011e189293b278f07d346aa7d))
* send push notifications for DM and group messages ([#660](https://github.com/stoatchat/stoatchat/issues/660)) ([52c0d2f](https://github.com/stoatchat/stoatchat/commit/52c0d2f266b76d8975bba2d5e75c62bb30149c45))
* store server id in redis and in room metadata to be able to delete voice state in all scenarios ([#656](https://github.com/stoatchat/stoatchat/issues/656)) ([49c6289](https://github.com/stoatchat/stoatchat/commit/49c628958070e4f0a5edc764d3b48158589219d9))
* uname is missing from crond ([#675](https://github.com/stoatchat/stoatchat/issues/675)) ([dc4438b](https://github.com/stoatchat/stoatchat/commit/dc4438bc3c7b2cad8d442b3cd438afb9ed566a5e))

## [0.11.5](https://github.com/stoatchat/stoatchat/compare/v0.11.4...v0.11.5) (2026-02-17)


### Reverts

* disable user update events ([#593](https://github.com/stoatchat/stoatchat/issues/593)) ([1c98ead](https://github.com/stoatchat/stoatchat/commit/1c98ead69579b4700be0b51c9020bb8402336cc6))

## [0.11.4](https://github.com/stoatchat/stoatchat/compare/v0.11.3...v0.11.4) (2026-02-16)


### Bug Fixes

* add separate config option for redis events replica url ([#590](https://github.com/stoatchat/stoatchat/issues/590)) ([a75e4ea](https://github.com/stoatchat/stoatchat/commit/a75e4eabfc4b34aba7620c82ba77558a32d9e10a))

## [0.11.3](https://github.com/stoatchat/stoatchat/compare/v0.11.2...v0.11.3) (2026-02-13)


### Bug Fixes

* cut presence traffic too while we engineer a new events architecture ([#561](https://github.com/stoatchat/stoatchat/issues/561)) ([1f8ea96](https://github.com/stoatchat/stoatchat/commit/1f8ea963ad742f693f405e6438f1c343c81e6579))

## [0.11.2](https://github.com/stoatchat/stoatchat/compare/v0.11.1...v0.11.2) (2026-02-13)


### Bug Fixes

* cut events traffic while we engineer a new events architecture ([#559](https://github.com/stoatchat/stoatchat/issues/559)) ([a11986b](https://github.com/stoatchat/stoatchat/commit/a11986ba1ad16b672ff1080913a684567d88adbb))

## [0.11.1](https://github.com/stoatchat/stoatchat/compare/v0.11.0...v0.11.1) (2026-02-13)


### Bug Fixes

* bots in multiple voice channel logic ([#544](https://github.com/stoatchat/stoatchat/issues/544)) ([94cb916](https://github.com/stoatchat/stoatchat/commit/94cb916231b9b8befb2e94065917ff40815bec52))

## [0.11.0](https://github.com/stoatchat/stoatchat/compare/v0.10.3...v0.11.0) (2026-02-10)


### Features

* appeal to the almighty Spamhaus ([#524](https://github.com/stoatchat/stoatchat/issues/524)) ([5132270](https://github.com/stoatchat/stoatchat/commit/5132270f2edd6df25ce414daa42ed1b2aa6fa7a9))

## [0.10.3](https://github.com/stoatchat/stoatchat/compare/v0.10.2...v0.10.3) (2026-02-07)


### Bug Fixes

* update `Revolt` -&gt; `Stoat` in email titles/desc. ([#508](https://github.com/stoatchat/stoatchat/issues/508)) ([84483ce](https://github.com/stoatchat/stoatchat/commit/84483cee7af3e5dfa16f7fe13e334c4d9f5abd60))

## [0.10.2](https://github.com/stoatchat/stoatchat/compare/v0.10.1...v0.10.2) (2026-01-25)


### Bug Fixes

* thumbnailification requires rgb8/rgba8 ([#505](https://github.com/stoatchat/stoatchat/issues/505)) ([413aa04](https://github.com/stoatchat/stoatchat/commit/413aa04dcaf8bff3935ed1e5f31432e11a03ce6f))

## [0.10.1](https://github.com/stoatchat/stoatchat/compare/v0.10.0...v0.10.1) (2026-01-25)


### Bug Fixes

* use Rust 1.92.0 for Docker build ([#503](https://github.com/stoatchat/stoatchat/issues/503)) ([98da8a2](https://github.com/stoatchat/stoatchat/commit/98da8a28a0aa2fee4e8eee1d86bd7c49e3187477))

## [0.10.0](https://github.com/stoatchat/stoatchat/compare/v0.9.4...v0.10.0) (2026-01-25)


### Features

* allow kicking members from voice channels ([#495](https://github.com/stoatchat/stoatchat/issues/495)) ([0dc5442](https://github.com/stoatchat/stoatchat/commit/0dc544249825a49c793309edee5ec1838458a6da))
* repository architecture for files crate w. added tests ([#498](https://github.com/stoatchat/stoatchat/issues/498)) ([01ded20](https://github.com/stoatchat/stoatchat/commit/01ded209c62208fc906d6aab9b08c04e860e10ef))


### Bug Fixes

* expose ratelimit headers via cors ([#496](https://github.com/stoatchat/stoatchat/issues/496)) ([a1a2125](https://github.com/stoatchat/stoatchat/commit/a1a21252d0ad58937e41f16e5fb86f96bebd2a51))

## [0.9.4](https://github.com/stoatchat/stoatchat/compare/v0.9.3...v0.9.4) (2026-01-10)


### Bug Fixes

* checkout repo. before bumping lock ([#490](https://github.com/stoatchat/stoatchat/issues/490)) ([b2da2a8](https://github.com/stoatchat/stoatchat/commit/b2da2a858787853be43136fd526a0bd72baf78ef))
* persist credentials for git repo ([#492](https://github.com/stoatchat/stoatchat/issues/492)) ([c674a9f](https://github.com/stoatchat/stoatchat/commit/c674a9fd4e0abbd51569870e4b38074d4a1de03c))

## [0.9.3](https://github.com/stoatchat/stoatchat/compare/v0.9.2...v0.9.3) (2026-01-10)


### Bug Fixes

* pipeline fixes ([#487](https://github.com/stoatchat/stoatchat/issues/487)) ([aeeafeb](https://github.com/stoatchat/stoatchat/commit/aeeafebefc36a43a656cf797c9251ca50292733c))

## [0.9.2](https://github.com/stoatchat/stoatchat/compare/v0.9.1...v0.9.2) (2026-01-10)


### Bug Fixes

* disable publish for services ([#485](https://github.com/stoatchat/stoatchat/issues/485)) ([d13609c](https://github.com/stoatchat/stoatchat/commit/d13609c37279d6a40445dcd99564e5c3dd03bac1))

## [0.9.1](https://github.com/stoatchat/stoatchat/compare/v0.9.0...v0.9.1) (2026-01-10)


### Bug Fixes

* **ci:** pipeline fixes (marked as fix to force release) ([#483](https://github.com/stoatchat/stoatchat/issues/483)) ([303e52b](https://github.com/stoatchat/stoatchat/commit/303e52b476585eea81c33837f1b01506ce387684))

## [0.9.0](https://github.com/stoatchat/stoatchat/compare/v0.8.8...v0.9.0) (2026-01-10)


### Features

* add id field to role ([#470](https://github.com/stoatchat/stoatchat/issues/470)) ([2afea56](https://github.com/stoatchat/stoatchat/commit/2afea56e56017f02de98e67316b4457568ad5b26))
* add ratelimits to gifbox ([1542047](https://github.com/stoatchat/stoatchat/commit/154204742d21cbeff6e2577b00f50b495ea44631))
* include groups and dms in fetch mutuals ([caa8607](https://github.com/stoatchat/stoatchat/commit/caa86074680d46223cebc20f41e9c91c41ec825d))
* include member payload in ServerMemberJoin event ([480f210](https://github.com/stoatchat/stoatchat/commit/480f210ce85271e13d1dac58a5dae08de108579d))
* initial work on tenor gif searching ([b0c977b](https://github.com/stoatchat/stoatchat/commit/b0c977b324b8144c1152589546eb8fec5954c3e7))
* make message lexer use unowned string ([1561481](https://github.com/stoatchat/stoatchat/commit/1561481eb4cdc0f385fbf0a81e4950408050e11f))
* ready payload field customisation ([db57706](https://github.com/stoatchat/stoatchat/commit/db577067948f13e830b5fb773034e9713a1abaff))
* require auth for search ([b5cd5e3](https://github.com/stoatchat/stoatchat/commit/b5cd5e30ef7d5e56e8964fb7c543965fa6bf5a4a))
* trending and categories routes ([5885e06](https://github.com/stoatchat/stoatchat/commit/5885e067a627b8fff1c8ce2bf9e852ff8cf3f07a))
* voice chats v2 ([#414](https://github.com/stoatchat/stoatchat/issues/414)) ([d567155](https://github.com/stoatchat/stoatchat/commit/d567155f124e4da74115b1a8f810062f7c6559d9))


### Bug Fixes

* add license to revolt-parser ([5335124](https://github.com/stoatchat/stoatchat/commit/53351243064cac8d499dd74284be73928fa78a43))
* allow for disabling default features ([65fbd36](https://github.com/stoatchat/stoatchat/commit/65fbd3662462aed1333b79e59155fa6377e83fcc))
* apple music to use original url instead of metadata url ([bfe4018](https://github.com/stoatchat/stoatchat/commit/bfe4018e436a4075bae780dd4d35a9b58315e12f))
* apply uname fix to january and autumn ([8f9015a](https://github.com/stoatchat/stoatchat/commit/8f9015a6ff181d208d9269ab8691bd417d39811a))
* **ci:** publish images under stoatchat and remove docker hub ([d65c1a1](https://github.com/stoatchat/stoatchat/commit/d65c1a1ab3bdc7e5684b03f280af77d881661a3d))
* correct miniz_oxide in lockfile ([#478](https://github.com/stoatchat/stoatchat/issues/478)) ([5d27a91](https://github.com/stoatchat/stoatchat/commit/5d27a91e901dd2ea3e860aeaed8468db6c5f3214))
* correct shebang for try-tag-and-release ([050ba16](https://github.com/stoatchat/stoatchat/commit/050ba16d4adad5d0fb247867aa3e94e3d42bd12d))
* correct string_cache in lockfile ([#479](https://github.com/stoatchat/stoatchat/issues/479)) ([0b178fc](https://github.com/stoatchat/stoatchat/commit/0b178fc791583064bf9ca94b1d39b42d021e1d79))
* don't remove timeouts when a member leaves a server ([#409](https://github.com/stoatchat/stoatchat/issues/409)) ([e635bc2](https://github.com/stoatchat/stoatchat/commit/e635bc23ec857d648d5705e1a3875d7bc3402b0d))
* don't update the same field while trying to remove it ([f4ee35f](https://github.com/stoatchat/stoatchat/commit/f4ee35fb093ca49f0a64ff4b17fd61587df28145)), closes [#392](https://github.com/stoatchat/stoatchat/issues/392)
* github webhook incorrect payload and formatting ([#468](https://github.com/stoatchat/stoatchat/issues/468)) ([dc9c82a](https://github.com/stoatchat/stoatchat/commit/dc9c82aa4e9667ea6639256c65ac8de37a24d1f7))
* implement Serialize to ClientMessage ([dea0f67](https://github.com/stoatchat/stoatchat/commit/dea0f675dde7a63c7a59b38d469f878b7a8a3af4))
* newly created roles should be ranked the lowest ([947eb15](https://github.com/stoatchat/stoatchat/commit/947eb15771ed6785b3dcd16c354c03ded5e4cbe0))
* permit empty `remove` array in edit requests ([6ad3da5](https://github.com/stoatchat/stoatchat/commit/6ad3da5f35f989a2e7d8e29718b98374248e76af))
* preserve order of replies in message ([#447](https://github.com/stoatchat/stoatchat/issues/447)) ([657a3f0](https://github.com/stoatchat/stoatchat/commit/657a3f08e5d652814bbf0647e089ed9ebb139bbf))
* prevent timing out members which have TimeoutMembers permission ([e36fc97](https://github.com/stoatchat/stoatchat/commit/e36fc9738bac0de4f3fcbccba521f1e3754f7ae7))
* relax settings name regex ([3a34159](https://github.com/stoatchat/stoatchat/commit/3a3415915f0d0fdce1499d47a2b7fa097f5946ea))
* remove authentication tag bytes from attachment download ([32e6600](https://github.com/stoatchat/stoatchat/commit/32e6600272b885c595c094f0bc69459250220dcb))
* rename openapi operation ids ([6048587](https://github.com/stoatchat/stoatchat/commit/6048587d348fbca0dc3a9b47690c56df8fece576)), closes [#406](https://github.com/stoatchat/stoatchat/issues/406)
* respond with 201 if no body in requests ([#465](https://github.com/stoatchat/stoatchat/issues/465)) ([24fedf8](https://github.com/stoatchat/stoatchat/commit/24fedf8c4d9cd3160bdec97aa451520f8beaa739))
* swap to using reqwest for query building ([38dd4d1](https://github.com/stoatchat/stoatchat/commit/38dd4d10797b3e6e397fc219e818f379bdff19f2))
* use `trust_cloudflare` config value instead of env var ([cc7a796](https://github.com/stoatchat/stoatchat/commit/cc7a7962a882e1627fcd0bc75858a017415e8cfc))
* use our own result types instead of tenors types ([a92152d](https://github.com/stoatchat/stoatchat/commit/a92152d86da136997817e797c7af8e38731cdde8))
