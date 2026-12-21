PREFIX ?= /usr
all:
	@echo "demo build (fixture)"
install:
	mkdir -p $(DESTDIR)$(PREFIX)/bin
	printf '#!/bin/sh\necho demo-fixture\n' > $(DESTDIR)$(PREFIX)/bin/demo
	chmod +x $(DESTDIR)$(PREFIX)/bin/demo
