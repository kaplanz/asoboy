//
//  Logger.swift
//  Asoboy
//
//  Created by Zakhary Kaplan on 2025-08-06.
//

import AsoboyKit
import OSLog

/// Global logger.
let log = Logger()

/// Initializes the core logger.
func initLogger() {
    #if DEBUG
        do {
            try Log.bootstrap { event in
                // Format log message
                let msg = "[\(event.scope)]: \(event.message)"
                // Write to console
                switch event.level {
                case .error:
                    log.error("\(msg)")
                case .warn:
                    log.warning("\(msg)")
                case .info:
                    log.info("\(msg)")
                case .debug:
                    log.debug("\(msg)")
                case .trace:
                    log.trace("\(msg)")
                }
            }
            Log.setLevel(.warn)
        } catch {
            log.error("failed to initialize logging: \(error)")
        }
    #endif
}
