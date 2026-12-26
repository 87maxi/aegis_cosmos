'use client'

import { motion } from 'framer-motion'
import { cn } from '@/lib/utils'

interface SectionTitleProps {
  title: string
  description?: string
  icon?: string
}

export function SectionTitle({ title, description, icon }: SectionTitleProps) {
  return (
    <motion.div
      initial={{ opacity: 0, y: -10 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.3 }}
      className="mb-4 sm:mb-6"
    >
      <div className="flex items-center space-x-2 sm:space-x-3">
        {icon && <motion.span 
          className="text-xl sm:text-2xl"
          animate={{ scale: [1, 1.1, 1] }}
          transition={{ duration: 2, repeat: Infinity }}
        >
          {icon}
        </motion.span>}
        <div>
          <h2 className="text-2xl sm:text-3xl font-display font-bold text-white">{title}</h2>
          {description && (
            <p className="text-sm sm:text-base text-muted-foreground mt-0.5 sm:mt-1">{description}</p>
          )}
        </div>
      </div>
      <motion.div 
        className="h-1 w-16 sm:w-20 bg-gradient-to-r from-primary via-secondary to-accent mt-2 sm:mt-3 rounded-full"
        initial={{ width: '0%' }}
        animate={{ width: '4rem' }}
        transition={{ duration: 0.5, delay: 0.2 }}
      />
    </motion.div>
  )
}
