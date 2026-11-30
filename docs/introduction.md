---
title: Introduction
weight: 1
---

`HasTranslations` stores translations in JSON columns on real framework models. It supports locale selection, fallbacks, nested object fields, getter/setter hooks, typed events, and SQL query scopes.

There is no translation table and no local framework replacement. Persistence uses the framework's model create/update builders, migrations, and JSON casts. Translation mutations are async and run inside an application scope so the real dispatcher can await listeners.

Start with [installation and setup](installation-setup.md), then [getting and setting translations](basic-usage/getting-and-settings-translations.md). These guides are private and must not be published.
