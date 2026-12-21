PREFIX ?= /usr
all:
	@echo "demo build (fixture)"
install:
	mkdir -p $(DESTDIR)$(PREFIX)/bin
	echo '#!/bin/sh' > $(DESTDIR)$(PREFIX)/bin/demo
	echo 'echo demo-fixture' >> $(DESTDIR)$(PREFIX)/bin/demo
	chmod +x $(DESTDIR)$(PREFIX)/bin/demo
