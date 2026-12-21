# Tasks, OAuth sending: Gmail and Microsoft

- [x] Fill in the proposal (decided with the user: built-in client IDs an account can override; send-only provider APIs)
- [x] Core: provider and client_id on an email account, vault format 9 with its migration and v9 fixture
- [x] Adapter: sign-in (PKCE, loopback), refresh, send through the Gmail API and Graph; tests against a fake
- [x] Commands and the account form: Sign in with Google or Microsoft, Your own client ID
- [x] e2e flow against a fake provider; screens checked in light and dark
- [x] Update each living spec the proposal names, the decision and release docs, CI secrets
- [x] Add the changelog line, changelog.d/6-oauth-sending-gmail-and-microsoft-xoauth.md

## Stopped at

Last done: all done; gate passes, 50 e2e flows pass
Next: flow finish
Open questions: none
