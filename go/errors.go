package qinfo

import "errors"

// ErrInvalidInput identifies an invalid argument.
var ErrInvalidInput = errors.New("invalid input")

// ErrNoValue identifies a quantity with no finite value or a failed convergence.
var ErrNoValue = errors.New("no value")

// InvalidInputError describes the first invalid argument.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is matches the invalid-input sentinel.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError describes why valid inputs could not produce a value.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is matches the no-value sentinel.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }
