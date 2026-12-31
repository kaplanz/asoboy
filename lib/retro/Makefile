# --------------------
# --    Project     --
# --------------------

# Package
CRATE ?= asoboy
RETRO ?= $(CRATE)_libretro


# --------------------
# --  Directories   --
# --------------------

# Build artifacts
BUILD ?= ./build

# C library
CAPI ?= ../../bind/capi


# --------------------
# --   Artifacts    --
# --------------------

# Static library
LIB = $(BUILD)/release/lib$(CRATE).a

# Sources
SRCS = src/libretro.c
HDRS = include/libretro.h $(CAPI)/include/$(CRATE).h

# Shared library
ifeq ($(shell uname -s),Darwin)
OUT = $(BUILD)/$(RETRO).dylib
else
OUT = $(BUILD)/$(RETRO).so
endif


# --------------------
# --     Flags      --
# --------------------

# Compiler flags
CFLAGS ?= -O3
override CFLAGS += -std=c23 -Wall -Wextra -fPIC \
	-fvisibility=hidden -I./include -I$(CAPI)/include

# Linker flags
#
# Only the libretro API is exported.
ifeq ($(shell uname -s),Darwin)
override LDFLAGS += -dynamiclib -Wl,-dead_strip -Wl,-exported_symbol,'_retro_*'
else
override LDFLAGS += -shared -Wl,--gc-sections -Wl,--exclude-libs,ALL
override LDLIBS += -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc
endif


# --------------------
# --    Targets     --
# --------------------

# Make targets
.PHONY: all
all: build

# Build all
.PHONY: build
build: $(OUT)

# Clean all
.PHONY: clean
clean:
	@rm -rfv $(BUILD)

# Static library
#
# Always invokes `cargo`, which tracks its own sources.
.PHONY: force
$(LIB): force
	@cargo rustc --package lib$(CRATE) --lib --crate-type staticlib \
		--release --target-dir $(BUILD)

# Shared library
$(OUT): $(SRCS) $(HDRS) $(LIB)
	@$(CC) $(CFLAGS) $(LDFLAGS) -o $@ $(SRCS) $(LIB) $(LDLIBS)
