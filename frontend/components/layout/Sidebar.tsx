"use client"

import * as React from "react"
import Link from "next/link"
import { usePathname } from "next/navigation"
import { cn } from "@/lib/utils"
import {
  HomeIcon,
  UserIcon,
  ShieldCheckIcon,
  KeyRoundIcon,
  GitBranchIcon,
  ScaleIcon,
  PlugIcon,
  SettingsIcon,
  ChevronLeft,
  ChevronRight,
} from "lucide-react"

// Navigation items configuration
const navigationItems = [
  {
    group: "Core",
    items: [
      {
        name: "Overview",
        href: "/",
        icon: HomeIcon,
        description: "Dashboard overview",
      },
      {
        name: "Identity",
        href: "/identity",
        icon: UserIcon,
        description: "Manage identities and DIDs",
      },
      {
        name: "Credentials",
        href: "/credentials",
        icon: ShieldCheckIcon,
        description: "Issue and manage credentials",
      },
      {
        name: "Privacy & ZK",
        href: "/privacy",
        icon: KeyRoundIcon,
        description: "Zero-knowledge proofs",
      },
    ],
  },
  {
    group: "Infrastructure",
    items: [
      {
        name: "Merkle Anchors",
        href: "/merkle",
        icon: GitBranchIcon,
        description: "Merkle tree management",
      },
      {
        name: "Governance",
        href: "/governance",
        icon: ScaleIcon,
        description: "Network governance",
      },
      {
        name: "Integrations",
        href: "/integrations",
        icon: PlugIcon,
        description: "API and webhooks",
      },
    ],
  },
  {
    group: "System",
    items: [
      {
        name: "Settings",
        href: "/settings",
        icon: SettingsIcon,
        description: "System settings",
      },
    ],
  },
]

interface SidebarProps {
  collapsed?: boolean
  onToggle?: () => void
}

export function Sidebar({ collapsed = false, onToggle }: SidebarProps) {
  const pathname = usePathname()
  const [expandedGroups, setExpandedGroups] = React.useState<Record<string, boolean>>({
    Core: true,
    Infrastructure: true,
    System: true,
  })

  const toggleGroup = (groupName: string) => {
    setExpandedGroups((prev) => ({
      ...prev,
      [groupName]: !prev[groupName],
    }))
  }

  const isActive = (href: string) => {
    if (href === "/") {
      return pathname === "/"
    }
    return pathname?.startsWith(href)
  }

  return (
    <aside
      className={cn(
        "fixed left-0 top-0 z-40 h-full border-r border-border bg-background transition-all duration-300",
        collapsed ? "w-16" : "w-64"
      )}
    >
      {/* Logo Area */}
      <div className="flex h-16 items-center justify-between border-b border-border px-4">
        {!collapsed && (
          <div className="flex items-center space-x-2">
            <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-primary/20">
              <svg className="h-5 w-5 text-primary" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth={2}
                  d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z"
                />
              </svg>
            </div>
            <span className="font-display font-bold text-lg text-foreground">AEGIS</span>
          </div>
        )}
        {collapsed && (
          <div className="flex h-8 w-8 items-center justify-center rounded-lg bg-primary/20">
            <svg className="h-5 w-5 text-primary" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path
                strokeLinecap="round"
                strokeLinejoin="round"
                strokeWidth={2}
                d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z"
              />
            </svg>
          </div>
        )}
        <button
          onClick={onToggle}
          className="hidden lg:flex h-8 w-8 items-center justify-center rounded-lg hover:bg-muted transition-colors"
          aria-label={collapsed ? "Expand sidebar" : "Collapse sidebar"}
        >
          {collapsed ? <ChevronRight className="h-4 w-4" /> : <ChevronLeft className="h-4 w-4" />}
        </button>
      </div>

      {/* Navigation */}
      <nav className="flex-1 overflow-y-auto py-4">
        {navigationItems.map((item) => (
          <div key={item.group}>
            {/* Group Header */}
            {!collapsed && (
              <button
                onClick={() => toggleGroup(item.group)}
                className="flex w-full items-center justify-between px-4 py-2 text-xs font-semibold uppercase tracking-wider text-muted-foreground hover:text-foreground transition-colors"
              >
                <span>{item.group}</span>
                <svg
                  className={cn("h-4 w-4 transition-transform", !expandedGroups[item.group] && "rotate-180")}
                  fill="none"
                  viewBox="0 0 24 24"
                  stroke="currentColor"
                >
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 9l-7 7-7-7" />
                </svg>
              </button>
            )}

            {/* Group Items */}
            {expandedGroups[item.group] && (
              <div className={cn("space-y-1", collapsed && "px-2")}>
                {item.items.map((navItem) => (
                  <Link
                    key={navItem.href}
                    href={navItem.href}
                    className={cn(
                      "flex items-center space-x-3 rounded-lg px-4 py-2.5 text-sm font-medium transition-all",
                      isActive(navItem.href)
                        ? "bg-primary/10 text-primary"
                        : "text-muted-foreground hover:bg-muted hover:text-foreground"
                    )}
                  >
                    <navItem.icon className={cn("h-5 w-5", isActive(navItem.href) && "text-primary")} />
                    {!collapsed && (
                      <div className="flex flex-col items-start">
                        <span>{navItem.name}</span>
                        <span className="text-xs text-muted-foreground">{navItem.description}</span>
                      </div>
                    )}
                  </Link>
                ))}
              </div>
            )}
          </div>
        ))}
      </nav>

      {/* Bottom Actions */}
      <div className="border-t border-border p-4">
        {collapsed ? (
          <button
            className="flex h-10 w-full items-center justify-center rounded-lg hover:bg-muted transition-colors"
            aria-label="Settings"
          >
            <SettingsIcon className="h-5 w-5" />
          </button>
        ) : (
          <Link
            href="/settings"
            className="flex items-center space-x-3 rounded-lg px-4 py-2.5 text-sm font-medium text-muted-foreground hover:bg-muted hover:text-foreground transition-all"
          >
            <SettingsIcon className="h-5 w-5" />
            <span>Settings</span>
          </Link>
        )}
      </div>
    </aside>
  )
}

export default Sidebar
