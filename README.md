# fs-connection-telegram

The Telegram connection of FreeSynergy: a group's own bot behind the common connection base (`fs-core-connections`).

Bot only, by decision: no user-account (MTProto) automation in this connection. Long polling only: no webhook and no listener of its own. Every request goes through the one egress door of the connection module; the token is never logged and never echoed in an error.

No code yet; the first slice is the connection over a fake door, after this skeleton.

Parts of this repository are written with the help of AI (Claude, Anthropic); every change is reviewed.
