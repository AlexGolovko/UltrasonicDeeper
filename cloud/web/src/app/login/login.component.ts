import {Component} from '@angular/core';
import {MatFormField} from "@angular/material/form-field";
import {MatInput} from "@angular/material/input";
import {MatButton} from "@angular/material/button";
import {MatCard, MatCardContent, MatCardHeader, MatCardTitle} from "@angular/material/card";
import {FormBuilder, FormGroup, FormsModule, ReactiveFormsModule, Validators} from "@angular/forms";
import {HttpClient} from "@angular/common/http";
import {baseUrl} from "../app.config";
import {Router} from "@angular/router";
import {routes} from "../app.routes";
import {AuthService} from "../service/auth.service";

@Component({
  selector: 'app-login',
  standalone: true,
  imports: [
    MatFormField,
    MatInput,
    MatButton,
    MatCardContent,
    MatCardTitle,
    MatCardHeader,
    MatCard,
    FormsModule,
    ReactiveFormsModule
  ],
  templateUrl: './login.component.html',
  styleUrl: './login.component.css'
})
export class LoginComponent {
  loginForm: FormGroup;

  constructor(private http: HttpClient, private router: Router, private authService: AuthService, private formBuilder: FormBuilder) {
    this.loginForm = this.formBuilder.group({
      username: ['', Validators.required], // Initialize form controls with validators
      password: ['', Validators.required]
    });
  }

  onSubmit() {
    const {username, password} = this.loginForm.value;
    this.authService.login(username, password)
      .subscribe(
        next => {
          this.router.navigateByUrl("/dashboard")
        },
        error => {
          this.router.navigateByUrl("/signup")
        }
      )
  }
}
