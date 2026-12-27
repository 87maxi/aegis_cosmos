import * as React from "react"
import { cva, type VariantProps } from "class-variance-authority"

import { cn } from "@/lib/utils"

const separatorVariants = cva("shrink-0 bg-border", {
  variants: {
    orientation: {
      horizontal: "h-[1px] w-full",
      vertical: "h-full w-[1px]",
    },
  },
  defaultVariants: {
    orientation: "horizontal",
  },
})

export interface SeparatorProps
  extends React.HTMLAttributes<HTMLDivElement>,
    VariantProps<typeof separatorVariants> {
  /**
   * Whether to show the label (if provided)
   * @default true
   */
  decorative?: boolean
  /**
   * Label to display on the separator
   */
  label?: React.ReactNode
}

const Separator = React.forwardRef<HTMLDivElement, SeparatorProps>(
  ({ className, orientation = "horizontal", decorative, label, ...props }, ref) => {
    if (label) {
      return (
        <div className="flex items-center gap-4" ref={ref} {...props}>
          <div className={cn("h-[1px] flex-1", separatorVariants({ orientation, className }))} />
          <span className="text-sm text-muted-foreground whitespace-nowrap">{label}</span>
        </div>
      )
    }

    return (
      <div
        ref={ref}
        role="separator"
        aria-orientation={orientation as "horizontal" | "vertical" | undefined}
        className={cn(separatorVariants({ orientation, className }))}
        {...props}
      />
    )
  }
)

Separator.displayName = "Separator"

export { Separator, separatorVariants }
