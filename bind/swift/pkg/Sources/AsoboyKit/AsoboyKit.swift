//
//  AsoboyKit.swift
//  AsoboyKit
//
//  Created by Zakhary Kaplan on 2026-12-31.
//

internal import AsoboyFFI

/// Library version.
public let version = String(cString: asoboy_version())
