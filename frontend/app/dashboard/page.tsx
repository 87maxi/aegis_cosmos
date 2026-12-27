'use client'

import { motion } from 'framer-motion'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import {
  Sparkles,
  TrendingUp,
  ShieldCheck,
  KeyRound,
  Activity,
  ArrowUpRight,
  ArrowDownRight,
  Users,
  DollarSign,
} from 'lucide-react'

// Mock data for dashboard
const stats = [
  {
    title: 'Total Value Locked',
    value: '$2,847,392',
    change: '+12.5%',
    trend: 'up',
    icon: DollarSign,
    color: 'primary',
  },
  {
    title: 'Active Identities',
    value: '1,247',
    change: '+8.3%',
    trend: 'up',
    icon: Users,
    color: 'secondary',
  },
  {
    title: 'Verified Credentials',
    value: '8,934',
    change: '+23.1%',
    trend: 'up',
    icon: ShieldCheck,
    color: 'accent',
  },
  {
    title: 'ZK Proofs Generated',
    value: '3,521',
    change: '+15.7%',
    trend: 'up',
    icon: KeyRound,
    color: 'info',
  },
]

const recentActivity = [
  {
    id: '1',
    type: 'credential_issued',
    user: '0x742d35...8a91',
    credential: 'KYC Certificate',
    time: '2 minutes ago',
    status: 'success',
  },
  {
    id: '2',
    type: 'asset_minted',
    user: '0x8a3f21...4b72',
    credential: 'Real Estate Token',
    time: '15 minutes ago',
    status: 'success',
  },
  {
    id: '3',
    type: 'proof_verified',
    user: '0x1c9e45...3d84',
    credential: 'ZK Identity Proof',
    time: '1 hour ago',
    status: 'success',
  },
  {
    id: '4',
    type: 'compliance_check',
    user: '0x5b8a72...9c15',
    credential: 'AML Screening',
    time: '2 hours ago',
    status: 'pending',
  },
]

const systemStatus = [
  { name: 'Cosmos RPC', status: 'operational', uptime: '99.9%' },
  { name: 'Solana RPC', status: 'operational', uptime: '99.8%' },
  { name: 'ZK Verifier', status: 'operational', uptime: '100%' },
  { name: 'Governance Contract', status: 'operational', uptime: '99.7%' },
]

export default function Dashboard() {
  return (
    <div className="space-y-6">
      {/* Header */}
      <motion.div
        initial={{ opacity: 0, y: -20 }}
        animate={{ opacity: 1, y: 0 }}
        className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4"
      >
        <div>
          <h1 className="text-3xl font-display font-bold text-foreground">
            Dashboard Overview
          </h1>
          <p className="text-muted-foreground mt-1">
            Monitor your AEGIS platform activities and system status
          </p>
        </div>
        <div className="flex items-center space-x-2">
          <Button variant="outline" size="sm">
            <Activity className="h-4 w-4 mr-2" />
            Refresh Data
          </Button>
          <Button variant="glow" size="sm">
            <Sparkles className="h-4 w-4 mr-2" />
            New Action
          </Button>
        </div>
      </motion.div>

      {/* Stats Grid */}
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ delay: 0.1 }}
        className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4"
      >
        {stats.map((stat, index) => (
          <motion.div
            key={stat.title}
            initial={{ opacity: 0, y: 20 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ delay: 0.1 + index * 0.1 }}
          >
            <Card className="hover:shadow-lg transition-shadow duration-300 border-border">
              <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
                <CardTitle className="text-sm font-medium text-muted-foreground">
                  {stat.title}
                </CardTitle>
                <stat.icon className={`h-4 w-4 text-${stat.color}-500`} />
              </CardHeader>
              <CardContent>
                <div className="flex items-center justify-between">
                  <div className="text-2xl font-display font-bold text-foreground">
                    {stat.value}
                  </div>
                  <div className="flex items-center text-xs text-muted-foreground">
                    {stat.trend === 'up' ? (
                      <ArrowUpRight className="h-4 w-4 text-green-500 mr-1" />
                    ) : (
                      <ArrowDownRight className="h-4 w-4 text-red-500 mr-1" />
                    )}
                    {stat.change}
                    <span className="ml-1">from last month</span>
                  </div>
                </div>
              </CardContent>
            </Card>
          </motion.div>
        ))}
      </motion.div>

      {/* Main Content Grid */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        {/* Recent Activity */}
        <motion.div
          className="lg:col-span-2"
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ delay: 0.3 }}
        >
          <Card className="border-border">
            <CardHeader>
              <div className="flex items-center justify-between">
                <div>
                  <CardTitle className="text-lg">Recent Activity</CardTitle>
                  <CardDescription>
                    Latest actions on the AEGIS platform
                  </CardDescription>
                </div>
                <Button variant="ghost" size="sm">
                  View All
                  <ArrowUpRight className="h-4 w-4 ml-1" />
                </Button>
              </div>
            </CardHeader>
            <CardContent>
              <div className="space-y-4">
                {recentActivity.map((activity, index) => (
                  <motion.div
                    key={activity.id}
                    initial={{ opacity: 0, x: -20 }}
                    animate={{ opacity: 1, x: 0 }}
                    transition={{ delay: 0.3 + index * 0.1 }}
                    className="flex items-center justify-between p-3 rounded-lg hover:bg-muted/50 transition-colors"
                  >
                    <div className="flex items-center space-x-3">
                      <div className="flex h-10 w-10 items-center justify-center rounded-full bg-primary/10">
                        {activity.type === 'credential_issued' && (
                          <ShieldCheck className="h-5 w-5 text-primary" />
                        )}
                        {activity.type === 'asset_minted' && (
                          <TrendingUp className="h-5 w-5 text-secondary" />
                        )}
                        {activity.type === 'proof_verified' && (
                          <KeyRound className="h-5 w-5 text-accent" />
                        )}
                        {activity.type === 'compliance_check' && (
                          <Activity className="h-5 w-5 text-yellow-500" />
                        )}
                      </div>
                      <div>
                        <p className="text-sm font-medium">{activity.credential}</p>
                        <p className="text-xs text-muted-foreground">{activity.user}</p>
                      </div>
                    </div>
                    <div className="flex items-center space-x-2">
                      <Badge
                        variant={
                          activity.status === 'success'
                            ? 'default'
                            : activity.status === 'pending'
                            ? 'secondary'
                            : 'outline'
                        }
                      >
                        {activity.status}
                      </Badge>
                      <span className="text-xs text-muted-foreground">
                        {activity.time}
                      </span>
                    </div>
                  </motion.div>
                ))}
              </div>
            </CardContent>
          </Card>
        </motion.div>

        {/* System Status */}
        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ delay: 0.4 }}
        >
          <Card className="border-border">
            <CardHeader>
              <CardTitle className="text-lg">System Status</CardTitle>
              <CardDescription>
                Real-time status of AEGIS infrastructure
              </CardDescription>
            </CardHeader>
            <CardContent>
              <div className="space-y-4">
                {systemStatus.map((service, index) => (
                  <motion.div
                    key={service.name}
                    initial={{ opacity: 0, x: 20 }}
                    animate={{ opacity: 1, x: 0 }}
                    transition={{ delay: 0.4 + index * 0.1 }}
                    className="flex items-center justify-between"
                  >
                    <div className="flex items-center space-x-2">
                      <div className="h-2 w-2 rounded-full bg-green-500" />
                      <span className="text-sm font-medium">{service.name}</span>
                    </div>
                    <div className="flex items-center space-x-2">
                      <span className="text-xs text-muted-foreground">
                        {service.uptime} uptime
                      </span>
                      <Badge variant="default" className="text-xs">
                        Active
                      </Badge>
                    </div>
                  </motion.div>
                ))}
              </div>

              {/* Quick Actions */}
              <div className="mt-6 space-y-2">
                <Button variant="outline" className="w-full justify-start">
                  <ShieldCheck className="h-4 w-4 mr-2" />
                  View Compliance Reports
                </Button>
                <Button variant="outline" className="w-full justify-start">
                  <KeyRound className="h-4 w-4 mr-2" />
                  ZK Proof Analytics
                </Button>
                <Button variant="outline" className="w-full justify-start">
                  <TrendingUp className="h-4 w-4 mr-2" />
                  Asset Performance
                </Button>
              </div>
            </CardContent>
          </Card>
        </motion.div>
      </div>

      {/* Quick Stats Footer */}
      <motion.div
        initial={{ opacity: 0, y: 20 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ delay: 0.5 }}
        className="grid grid-cols-1 md:grid-cols-3 gap-4"
      >
        <Card className="border-border">
          <CardContent className="pt-6">
            <div className="flex items-center space-x-4">
              <div className="flex h-12 w-12 items-center justify-center rounded-lg bg-primary/10">
                <ShieldCheck className="h-6 w-6 text-primary" />
              </div>
              <div>
                <p className="text-2xl font-display font-bold text-foreground">
                  99.9%
                </p>
                <p className="text-sm text-muted-foreground">
                  Compliance Rate
                </p>
              </div>
            </div>
          </CardContent>
        </Card>

        <Card className="border-border">
          <CardContent className="pt-6">
            <div className="flex items-center space-x-4">
              <div className="flex h-12 w-12 items-center justify-center rounded-lg bg-secondary/10">
                <KeyRound className="h-6 w-6 text-secondary" />
              </div>
              <div>
                <p className="text-2xl font-display font-bold text-foreground">
                  50ms
                </p>
                <p className="text-sm text-muted-foreground">
                  Avg Proof Time
                </p>
              </div>
            </div>
          </CardContent>
        </Card>

        <Card className="border-border">
          <CardContent className="pt-6">
            <div className="flex items-center space-x-4">
              <div className="flex h-12 w-12 items-center justify-center rounded-lg bg-accent/10">
                <Users className="h-6 w-6 text-accent" />
              </div>
              <div>
                <p className="text-2xl font-display font-bold text-foreground">
                  12,447
                </p>
                <p className="text-sm text-muted-foreground">
                  Total Users
                </p>
              </div>
            </div>
          </CardContent>
        </Card>
      </motion.div>
    </div>
  )
}
