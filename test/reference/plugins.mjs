import { lastLoginMethod } from 'better-auth/plugins'
import { phoneNumber, username, twoFactor, admin, organization, jwt } from 'better-auth/plugins'
import { adminAc, userAc } from 'better-auth/plugins/admin/access'
import { passkey } from '@better-auth/passkey'
import { apiKey } from '@better-auth/api-key'
import { mcp } from '@better-auth/mcp'

export const origin = 'https://console.example.test'
export const resource = origin + '/mcp'
export const scope = 'mcp:read'

export function plugins(sendOTP,teams=true) {
  const organizations = organization({
    allowUserToCreateOrganization: false, teams: { enabled: teams }
  })
  return [
    username(),
    phoneNumber({
      otpLength: 6, expiresIn: 300, requireVerification: true, allowedAttempts: 5,
      phoneNumberValidator: n => /^\+1[2-9][0-9]{2}[2-9][0-9]{6}$/.test(n),
      sendOTP: sendOTP ?? (async () => { throw Error('SMS unavailable') })
    }),
    admin({
      adminRoles: ['superadmin', 'admin'], defaultRole: 'user',
      // Both privileged roles are protected targets. Only superadmin gets
      // Better Auth account-management permissions. Hono exposes neither API.
      roles: { superadmin: adminAc, admin: userAc, user: userAc, virtual: userAc }
    }),
    organizations,
    twoFactor({ issuer: 'Fixture', backupCodeOptions: { storeBackupCodes: 'encrypted' } }),
    passkey({
      rpID: 'console.example.test', rpName: 'Fixture', origin,
      authenticatorSelection: { userVerification: 'required', residentKey: 'preferred' }
    }),
    apiKey(['user', 'organization'].map(references => ({
      configId: references, references, disableKeyHashing: false,
      enableSessionForAPIKeys: false, requireName: true,
      keyExpiration: { defaultExpiresIn: 86400 * 30, disableCustomExpiresTime: true },
      permissions: { defaultPermissions: { workspace: ['read'] } }
    }))),
    jwt({ disableSettingJwtHeader: true }),
    mcp({
      resource, scopes: [scope], grantTypes: ['authorization_code'],
      loginPage: '/login', consentPage: '/identity/consent',
      allowDynamicClientRegistration: false, refreshTokenReuseInterval: 0,
      accessTokenExpiresIn: 300
    }),
    lastLoginMethod({
      cookieName: '__Host-fixture.last_used_login_method',
      maxAge: 2592000, storeInDatabase: false,
      customResolveMethod(ctx) {
        if (ctx.path === '/sign-in/username') return 'username'
        if (ctx.path === '/phone-number/verify') return 'sms'
        // Only username sign-in initiates this plugin's TOTP / recovery challenge.
        if (['/two-factor/verify-totp', '/two-factor/verify-backup-code'].includes(ctx.path)
            && ctx.getCookie(ctx.context.createAuthCookie('two_factor').name)) return 'username'
        return null
      },
      beforeStoreCookie(ctx, method) {
        return ['username','passkey','sms'].includes(method)
          && !!ctx.context.newSession?.session && !ctx.context.returned?.twoFactorRedirect
      }
    })
  ]
}
