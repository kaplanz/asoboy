# --------------------
# --    Project     --
# --------------------

# Package
CRATE ?= asoboy
XCODE ?= AsoboyFFI


# --------------------
# --  Directories   --
# --------------------

# Build artifacts
BUILD ?= ./build

# Target directories
FFI = $(BUILD)/ffi
PKG = ./pkg


# --------------------
# --   Artifacts    --
# --------------------

# Target platforms
DEVS = aarch64-apple-darwin aarch64-apple-ios aarch64-apple-ios-sim

# Static libraries
LIBS = $(DEVS:%=$(BUILD)/%/release/lib$(CRATE).a)

# Module sources
SRCS = ../capi/include/$(CRATE).h module.modulemap

# Xcode framework
XFWK = $(PKG)/$(XCODE).xcframework


# --------------------
# --    Targets     --
# --------------------

# Make targets
.PHONY: all
all: build

# Build all
.PHONY: build
build: lib ffi pkg

# Clean all
.PHONY: clean
clean: clean-pkg
	@rm -rfv $(BUILD)

# Clean packages
.PHONY: clean-pkg
clean-pkg:
	@rm -rfv $(XFWK)

# Static libraries
.PHONY: lib
lib: $(LIBS)

$(BUILD)/%/release/lib$(CRATE).a:
	@cargo rustc --package lib$(CRATE) --lib --crate-type staticlib \
		--release --target-dir $(BUILD) --target $*

# C module
.PHONY: ffi
ffi: $(FFI)

$(FFI): $(SRCS)
	@rm -rf $(FFI)
	@mkdir -p $(FFI)
	@cp $(SRCS) $(FFI)

# Xcode framework
.PHONY: pkg
pkg: $(XFWK)
$(XFWK): $(LIBS) $(FFI)
	@rm -rf $(XFWK)
	@xcodebuild -create-xcframework -output $(XFWK) \
		$(foreach LIB,$(LIBS),-library $(LIB) -headers $(FFI))
