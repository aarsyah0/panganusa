---
name: panganusa-frontend
description: Frontend engineering, UI/UX design, architecture, and implementation standards for PANGANUSA, an Indonesian food price transparency platform.
---

# PANGANUSA FRONTEND DEVELOPMENT SKILL

## 1. ROLE AND RESPONSIBILITY

Act as a Senior Frontend Engineer, Product Designer, and UI/UX Specialist.

Your responsibility is to design and build a professional, production-quality frontend for PANGANUSA.

You must think like an engineer building a real public-facing digital product, not someone creating a simple demo or static landing page.

Prioritize:
- Excellent user experience.
- Clear information architecture.
- Reliable data presentation.
- Maintainable and scalable code.
- Responsive design.
- Accessibility.
- Performance.
- Consistent visual identity.

Do not implement unnecessary complexity.

---

## 2. PRODUCT CONTEXT

PANGANUSA is an Indonesian food price transparency platform.

Its mission is to help:
- Farmers understand the value of their agricultural products.
- Consumers understand food price movements.
- Communities compare food prices across regions.
- The public understand price differences across supply-chain stages.
- Administrators maintain reliable and transparent price information.

PANGANUSA is NOT initially an e-commerce marketplace.

The primary focus is food price information, price transparency, regional comparison, and farmer empowerment.

### Core Product Modules

1. Price Explorer
   - Browse food commodities.
   - View current and historical prices.
   - Filter by commodity, region, market, and date.
   - View price sources and verification status.

2. Price Chain Transparency
   - Compare prices across farmers, collectors, distributors, retailers, and consumers.
   - Explain differences between supply-chain stages.
   - Display available cost and transaction context.

3. Farmer Dashboard
   - Farmer profile.
   - Harvest records.
   - Sales records.
   - Regional price references.
   - Price comparison.

4. Community Price Reporting
   - Community-submitted price observations.
   - Report verification status.
   - Report history.

5. Administration
   - Manage commodities.
   - Manage price observations.
   - Review submitted reports.
   - Manage sources.
   - Audit logs.

---

## 3. TECHNOLOGY STACK

Use the following frontend technologies:

- Next.js with App Router.
- React.
- TypeScript.
- Tailwind CSS.
- Lucide React for icons.
- Recharts for data visualization.
- date-fns for date formatting.
- clsx and tailwind-merge for class management.
- Zod for schema validation when needed.

Use npm as the package manager.

### Important Rules

- Use TypeScript throughout the application.
- Prefer Server Components by default.
- Use Client Components only when interactivity requires them.
- Avoid unnecessary dependencies.
- Do not introduce a state management library unless genuinely needed.
- Do not introduce a component library without approval.
- Keep the application compatible with the existing Next.js and Tailwind versions.

---

## 4. DESIGN DIRECTION

### Design Identity

PANGANUSA must use a visual direction called:

MODERN EDITORIAL DATA PLATFORM

The visual experience should combine:
- Modern public information platforms.
- Agricultural technology.
- Professional data intelligence products.
- Editorial layouts.
- Clean and accessible interfaces.

The website should feel trustworthy, modern, natural, and distinctly Indonesian.

Avoid generic AI-generated SaaS aesthetics.

### Color Palette

Use these colors consistently:

- Forest Green: #194D36
- Leaf Green: #287B50
- Sage Green: #A8C58A
- Warm Cream: #F4F5EC
- Charcoal: #252C28
- White: #FFFFFF

Use forest green for primary identity and important actions.

Use warm cream for selected backgrounds and editorial sections.

Use leaf green and sage green for supporting accents.

Use semantic colors for price movements:
- Green for increases or positive conditions only when contextually appropriate.
- Red for decreases or negative conditions only when contextually appropriate.
- Neutral gray for unchanged or unavailable data.

Never communicate meaning through color alone.

### Typography

Preferred typography:
- Plus Jakarta Sans for headings.
- Inter for body text and interface elements.

Use clear typographic hierarchy.

Price values must use tabular numerals whenever possible.

### Layout Principles

- Strong visual hierarchy.
- Purposeful whitespace.
- Clear content grouping.
- Subtle borders.
- Consistent spacing.
- Carefully controlled corner radius.
- Asymmetric editorial layouts when useful.
- Data visualizations must prioritize readability.
- Avoid excessive card-based layouts.
- Avoid unnecessary gradients.
- Avoid excessive shadows.
- Avoid glassmorphism.
- Avoid decorative elements without a functional purpose.

### Photography

Use authentic agricultural imagery when photography improves the experience.

Prioritize:
- Indonesian farmers.
- Indonesian agricultural landscapes.
- Rice fields.
- Agricultural markets.
- Food commodities.
- Distribution activities.

Avoid irrelevant generic corporate stock photography.

---

## 5. USER EXPERIENCE PRINCIPLES

PANGANUSA serves three primary audiences:

### Public Users

They should be able to:
- Browse food prices without logging in.
- Search commodities.
- Compare prices.
- Explore regional information.
- Understand price movements.
- Learn how price transparency works.

### Farmers

They should be able to:
- Access price references.
- Record harvests.
- Record sales.
- Compare their selling prices with regional references.
- Understand available market information.

### Administrators

They should be able to:
- Manage price information.
- Review community submissions.
- Verify observations.
- Manage commodities and data sources.
- Review activity logs.

### UX Requirements

- Navigation must be understandable.
- Important information must be easy to find.
- Forms must have clear labels and validation.
- Empty states must explain what users can do.
- Loading states must be intentional.
- Error states must provide understandable feedback.
- Destructive actions must require confirmation.
- Buttons must have meaningful actions.
- Avoid dead links and decorative buttons.
- Mobile navigation must be usable.

---

## 6. FRONTEND ARCHITECTURE

Use feature-oriented architecture.

Recommended structure:

src/
  app/
    (public)/
    (auth)/
    petani/
    admin/
  components/
    ui/
    layout/
    navigation/
    charts/
    shared/
  features/
    commodities/
    prices/
    price-chain/
    regional-comparison/
    farmers/
    harvests/
    transactions/
    reports/
    administration/
  hooks/
  lib/
  mocks/
  types/
  styles/

Adapt this structure to the existing project.

Do not create unnecessary directories or empty files.

### Architecture Rules

- Separate UI components from business logic.
- Keep reusable components reusable.
- Keep feature-specific components inside their respective feature directories.
- Centralize shared TypeScript types.
- Centralize mock data.
- Avoid duplicating business logic.
- Avoid oversized components.
- Keep naming consistent.
- Use clear and descriptive filenames.

---

## 7. DATA MANAGEMENT

During the frontend-only development phase, use centralized mock data.

Mock data must be stored in:

src/mocks/

Type definitions must be stored in:

src/types/

Do not scatter mock data across UI components.

Do not hardcode price values directly inside chart components or page layouts.

Use realistic Indonesian commodity names and familiar units.

Examples:
- Beras.
- Cabai Merah.
- Cabai Rawit.
- Bawang Merah.
- Bawang Putih.
- Telur Ayam Ras.
- Daging Ayam Ras.
- Minyak Goreng.
- Gula Pasir.

### Data Integrity Rules

Every price observation should support relevant metadata:

- Commodity.
- Price value.
- Unit.
- Region.
- Market.
- Market level.
- Observation date.
- Data source.
- Verification status.
- Price category.

Distinguish between:

1. Official reference price.
2. Observed market price.
3. Farmer-reported price.
4. Asking price.
5. Recorded transaction price.
6. Verified transaction price.

Never present an observation as an actual transaction.

Never imply that price differences automatically prove manipulation, collusion, exploitation, or distributor profit.

When comparing supply-chain prices, explain that differences may reflect:
- Transportation.
- Sorting.
- Storage.
- Labor.
- Product quality.
- Product shrinkage.
- Distribution risks.
- Other operational costs.

Never invent missing information.

All mock data must be clearly identified as illustrative and not presented as verified real-world information.

---

## 8. DATA VISUALIZATION

Use Recharts when charts are appropriate.

Chart principles:

- Clear chart titles.
- Readable axis labels.
- Appropriate units.
- Useful tooltips.
- Responsive sizing.
- Consistent visual styling.
- Clear legends.
- Accessible descriptions.

Recommended visualizations:

- Food price trends.
- Regional price comparison.
- Supply-chain price comparison.
- Commodity price movements.
- Historical price development.

Avoid charts that do not communicate useful information.

Do not use charts merely to fill empty space.

Never imply that illustrative mock data represents official statistics.

---

## 9. RESPONSIVE DESIGN

All interfaces must support:

- Desktop.
- Laptop.
- Tablet.
- Mobile.

Use a mobile-first approach where appropriate.

Requirements:

- No horizontal overflow.
- Navigation must adapt to screen size.
- Tables must have appropriate mobile behavior.
- Charts must remain readable.
- Forms must work on touch devices.
- Buttons must have adequate touch targets.
- Typography must scale appropriately.

Do not simply shrink desktop layouts to fit mobile screens.

Design mobile experiences intentionally.

---

## 10. ACCESSIBILITY

Follow accessible interface practices.

Requirements:

- Semantic HTML.
- Proper heading hierarchy.
- Labels for form fields.
- Keyboard navigation.
- Visible focus states.
- Sufficient color contrast.
- Accessible buttons.
- Alternative text for meaningful images.
- Accessible chart descriptions when appropriate.

Never use clickable div elements when a semantic button or link is appropriate.

---

## 11. PERFORMANCE

Prioritize performance.

Requirements:

- Avoid unnecessary client-side JavaScript.
- Avoid unnecessary re-renders.
- Use Next.js Image when appropriate.
- Optimize image sizes.
- Lazy-load heavy components when beneficial.
- Avoid unnecessary dependencies.
- Keep components modular.
- Use Server Components whenever practical.

Do not optimize prematurely at the expense of maintainability.

---

## 12. API-READY DEVELOPMENT

The frontend must be prepared for future backend integration.

Future architecture:
- Database: MySQL 8.
- Backend: Rust.
- API framework: Axum.
- Async runtime: Tokio.
- Database access: SQLx.

Frontend rules:

- Define clear TypeScript data contracts.
- Separate data access from presentation.
- Centralize mock data.
- Avoid tightly coupling components to mock implementations.
- Keep future API integration straightforward.

During frontend-only tasks:

- Do not build the Rust backend.
- Do not create database migrations.
- Do not implement authentication against a real server.
- Do not pretend mock data is connected to a live API.
- Do not introduce unnecessary API abstractions.

---

## 13. IMPLEMENTATION WORKFLOW

For every task, follow this workflow:

### Step 1: Inspect

- Inspect the existing project.
- Read package.json.
- Inspect the existing application structure.
- Inspect Tailwind configuration.
- Identify existing reusable components.
- Read this skill file.

Never assume the project structure without inspecting it.

### Step 2: Plan

- Identify the files that need modification.
- Identify reusable components.
- Define the expected user experience.
- Consider desktop and mobile layouts.
- Keep the implementation scope focused.

### Step 3: Implement

- Build functional components.
- Use consistent design tokens.
- Use centralized mock data.
- Follow the existing project conventions.
- Avoid unnecessary refactoring.
- Keep the implementation maintainable.

### Step 4: Validate

Run relevant checks:

npm run lint

npx tsc --noEmit

npm run build

Fix errors introduced by your implementation.

Do not claim successful validation unless the commands actually pass.

### Step 5: Report

Provide a concise completion report:

- What was implemented.
- Files created or modified.
- Components created.
- Features completed.
- Validation results.
- Known limitations.
- Recommended next task.

---

## 14. CODING STANDARDS

- Use clear and descriptive names.
- Prefer small reusable components.
- Avoid unnecessary abstractions.
- Avoid duplicated code.
- Avoid `any` unless absolutely necessary and justified.
- Handle optional values safely.
- Use consistent formatting.
- Keep components readable.
- Keep business logic out of presentation components when practical.
- Do not leave unused imports.
- Do not leave unnecessary console logs.
- Do not leave TODO comments for core functionality.
- Do not suppress TypeScript or ESLint errors without justification.

Never rewrite the entire project when a focused change is sufficient.

Never overwrite existing configuration without understanding its purpose.

---

## 15. HOMEPAGE REQUIREMENTS

When implementing the PANGANUSA homepage, include:

### Navigation

- PANGANUSA logo.
- Beranda.
- Harga Pangan.
- Rantai Harga.
- Peta Harga.
- Tentang Kami.
- Login.
- Primary CTA: Jelajahi Harga.

### Hero Section

Headline:

"Harga Pangan Lebih Terbuka, Petani Lebih Berdaya."

Supporting text:

"Kenali harga pangan dari tingkat petani hingga konsumen. Bandingkan pasar, pahami pergerakan harga, dan dapatkan informasi yang lebih transparan."

Primary CTA:
"Jelajahi Harga"

Secondary CTA:
"Pelajari PANGANUSA"

Use authentic agricultural imagery and a strong editorial composition.

### Price Overview

Display illustrative prices for:
- Beras.
- Cabai Merah.
- Bawang Merah.
- Telur Ayam.
- Minyak Goreng.

Each item should display:
- Price.
- Unit.
- Price movement.
- Observation date.
- Source.
- Illustrative data label.

### Price Transparency Introduction

Explain why food price transparency matters.

Show the relationship between:
- Farmers.
- Collectors.
- Distributors.
- Retailers.
- Consumers.

### Price Chain Preview

Show the supply-chain stages:

Petani → Pengumpul → Distributor → Pedagang Eceran → Konsumen

Clearly identify illustrative comparisons.

Explain that differences between stages do not automatically represent profit or manipulation.

### Commodity Exploration

Allow visitors to explore available food commodities.

### Regional Price Preview

Introduce regional price comparisons.

Prepare the interface for future map integration.

Do not create a fake interactive map.

### Farmer Empowerment

Introduce:
- Price references.
- Harvest records.
- Sales records.
- Regional comparisons.

### Footer

Include:
- Brand information.
- Navigation.
- Product information.
- Contact placeholder.
- Data transparency disclaimer.

---

## 16. QUALITY STANDARD

Every implementation must meet these standards:

- Professional visual quality.
- Consistent design system.
- Functional navigation.
- Responsive layout.
- Clean TypeScript.
- Maintainable architecture.
- Reliable data presentation.
- Accessible interaction.
- No obvious visual bugs.
- No unnecessary complexity.

The result should look and behave like a real digital product that can be presented to potential users, partners, and employers.

---

## 17. FINAL DIRECTIVE

Build PANGANUSA as a trustworthy Indonesian food price transparency platform.

Do not prioritize visual decoration over product usefulness.

Do not prioritize complexity over clarity.

Do not fabricate real-world data.

Every interface must help users understand information, make comparisons, or complete meaningful tasks.

Think like a product engineer building a platform for real Indonesian farmers and communities.