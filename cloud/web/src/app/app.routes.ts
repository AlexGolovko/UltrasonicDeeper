import {ActivatedRouteSnapshot, CanActivateFn, Router, RouterStateSnapshot, Routes} from '@angular/router';
import {LoginComponent} from "./login/login.component";
import {SignupComponent} from "./signup/signup.component";
import {DashboardComponent} from "./dashboard/dashboard.component";
import {AuthService} from "./service/auth.service";
import {inject} from "@angular/core";
import {HomeComponent} from "./home/home.component";
import {catchError, map, of} from "rxjs";

const canActivate: CanActivateFn = (
  route: ActivatedRouteSnapshot,
  state: RouterStateSnapshot,
) => {
  const router = inject(Router);
  return inject(AuthService).isAuthenticated()
    .pipe(
      map(isAuth => {
        return true;
      }),
      catchError(err => {
        return of(router.createUrlTree(["/login"]))
      })
    )
};


export const routes: Routes = [
  {path: "", component: HomeComponent},
  {path: "login", component: LoginComponent},
  {path: "signup", component: SignupComponent},
  {path: "dashboard", component: DashboardComponent, canActivate: [canActivate]},
];

