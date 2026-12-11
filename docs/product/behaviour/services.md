# Services behaviour: my price list and my clients' own prices

All services are in one file, `services.toml` (format: `docs/vault-format/service.md`).

### SERVICE-01 No services yet · auto
Given a vault without services
When I open Services
Then I see "No services yet." and an "New service" button, and the ? button at the top right says what a service is

### SERVICE-02 Adding a service needs only a name · auto
Given I clicked "New service"
When I type "Software Development" and save
Then `services.toml` has a service `software-development` with that name and nothing I didn't
fill in, and it is in the list

### SERVICE-03 Two services with the same name · auto
Given a service "Consulting"
When I add another service called "Consulting"
Then it gets the id `consulting-2`, and the first one is unchanged

### SERVICE-04 Renaming keeps the id · auto
Given the service "Consulting" with id `consulting`
When I rename it and save
Then the name changes and the id stays `consulting`, because schedules refer to it

### SERVICE-05 Saving one service leaves the others alone · auto
Given several services and client prices, with comments and keys I typed by hand
When I edit one service and save
Then only that service's entries change; the others, their client prices, comments and unknown
keys stay as they were, in the same order

### SERVICE-06 A client's own price · auto
Given the service "Software Development" at 300.00 EUR per week
When I add a client price "Example Technologies, 250.00 EUR" on it and save
Then `services.toml` has a `[[client_rates]]` entry for that client and service, and removing it
from the form and saving removes it

### SERVICE-07 Prices are whole minor units · auto
Given I type a rate "1,234.5" for a EUR service
When I save
Then the file says `rate = 123450`; a JPY rate "1500" is saved as `1500`

### SERVICE-08 Deleting a service · auto
Given a service no schedule uses
When I delete it and confirm
Then it and its client prices are removed from `services.toml`; invoices that used it keep
their own copy of the lines. A service a schedule uses can't be deleted, and I see which schedule

### SERVICE-09 What a line gets from a service · auto
Given the service "Software Development" (300.00 EUR per week, its own line text) and a client
price of 250.00 EUR for Example Technologies
When a line for Example Technologies picks the service
Then it gets the service's line text and unit, the rate 250.00 EUR, and the tax code from the
chain in `docs/vault-format/tax.md`; for another client the rate is 300.00 EUR

### SERVICE-10 A client's prices on the client · auto
Given client prices for Example Technologies on two services
When I open Example Technologies
Then I see both services with their prices; changing them is done on the service

### SERVICE-11 Unsaved changes, outside changes and a broken file · auto
Given the service form
Then leaving with unsaved changes asks first, an outside change to `services.toml` reloads an
untouched form or shows a bar on an edited one, and a `services.toml` that can't be read is
explained and never overwritten
